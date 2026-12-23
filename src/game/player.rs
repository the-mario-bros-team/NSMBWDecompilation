//! The sound library's four-slot sequence player, the gameplay player's
//! pose/state/effect queries, and the character-select lifecycle.
//!
//! # What this module covers
//!
//! Eight hundred and eighty-one functions (830 ledgered plus 51 untabled
//! bodies) from three evidence lanes, grouped by the
//! different things this game calls a "player":
//!
//! * the **sequence player** (sound) - a fixed table of four `0xA8`-byte
//!   **player slots** in BSS, the pool pair that stages their buffers, the two
//!   `OSAlarm` timers each slot carries, and the asynchronous-completion
//!   handlers that advance the slot state machine. Promoted from the
//!   `r80260_802ed` lane; addresses `0x80270000..0x80270B80`.
//! * the **player actor** (gameplay) - pose, animation and effect queries on
//!   the object the camera follows. Promoted from the `r80040_80080` lane;
//!   addresses `0x80048C40..0x8004CD20`. Wave 3 adds the remaining motion,
//!   animation-rate and effect siblings, `0x8004B290..0x8004D5A0`. Wave 4
//!   continues the speed/landing/effect paths through `0x8004D510` and adds
//!   the shared field accessors at `0x80056C70..0x80057AD0`. Wave 5 adds the
//!   movement-target dispatcher, the alternate animation-rate tables, the
//!   damage predicates, the state-indexed effect/sound tables, and the
//!   position-move helpers at `0x8004A2C0..0x8004F700`. Wave 14 adds the
//!   short attack/power-up poses and the character-swap handlers at
//!   `0x800480D0..0x8004E980`. Wave 22 adds the nine-state motion machine,
//!   the damage gates, hit acceptance, and the five model-effect records at
//!   `0x80048C70..0x80053700`; start at [`da_pl_base_set_hip_attack_effect`] or read the table in
//!   `docs/COVERAGE_WAVE22_PLAYER.md`. Wave 39 adds the five model-effect-record
//!   binders, the record-mode writers, the `+0x10D4` history shift register, the
//!   `0x8005E4xx` movement-bit stubs and the slot-array leaves at
//!   `0x800534B0..0x8005D090`; start at [`da_pl_base_init_collision`] or read the table in
//!   `docs/COVERAGE_WAVE39_PLAYER.md`. Wave 49 adds the `+0x1088` scratch-word
//!   rotate, the event-flag predicate and the four `+0xDEC` interface dispatch
//!   wrappers at `0x80057C80..0x80058110`, the two counter bytes at
//!   `0x800581A0..0x80058260`, the `+0x3B0` bit/slot writer at `0x80056370`,
//!   the two sub-object comparators at `0x800565A0..0x800565E0`, the
//!   `0x8005DC..` 12-byte track-entry table initialisers, and the remaining
//!   `+0x04`/`+0x06`/`+0x12` movement-bit leaves at `0x8005E460..0x8005E610`;
//!   start at [`da_pl_base_clear_follow_mame_kuribo`] or read the table in
//!   `docs/COVERAGE_WAVE49_PLAYER.md`. Wave 63 adds the four-slot player
//!   manager state machine and its slot-mask byte at `0x8005C930..0x8005D0D0`,
//!   plus the `0x8005E6E0..0x8005E9A0` attribute leaves and the spawn wrapper;
//!   start at [`da_py_demo_mng_start_control_demo_all`] or read
//!   `docs/COVERAGE_WAVE63_PLAYER.md`. Wave 72 adds the eight-byte attachment
//!   table at `+0x442` and its mask driver, the `0x800414A0..0x800448A0`
//!   release wrappers, the recursive `+0x30` chain walkers, the `+0x348`
//!   facing/angle leaves and the attach/hold state at
//!   `0x800414A0..0x80047D60`; start at [`player_no_ride_check`] or read
//!   `docs/COVERAGE_WAVE72_PLAYER.md`. Wave 74 adds the carry/throw manager at
//!   `0x8005B0F0..0x8005C210`, its six-phase state machine and the four-slot
//!   reservation array; start at [`da_py_demo_mng_ctor`] or read
//!   `docs/COVERAGE_WAVE74_PLAYER.md`. Wave 87 adds the fourteen constant table
//!   getters at `0x80040600..0x80042B30`, the `+0x30` chain-walk and name-compare
//!   twins at `0x800435D0..0x800436B0`, the four conditional teardown wrappers
//!   `0x80044E50..0x80046410`, the `0x80045EF0` sub-object tick, and the
//!   flag/state gates plus `+0x1464` interface leaves at
//!   `0x80046A50..0x8004A790`; start at [`state_virtual_id_super_id_800435d0`] or read
//!   `docs/COVERAGE_WAVE87_PLAYER.md`. Wave 88 adds the four-slot spawn-slot
//!   manager: the `+0x12` move-mask writers and the two `0x400`/`0x200` bit
//!   tests at `0x8005E2B0..0x8005E690`, the `0x80354E10`/`0x80354E20` id
//!   tables with their two resolvers, the reset pair, and the per-index
//!   byte/word accessors at `0x8005EA60..0x8005FC70`; start at
//!   [`da_py_mng_init_game`] or read `docs/COVERAGE_WAVE88_PLAYER.md`. Wave 91 adds the
//!   `+0x13F4..+0x1408` ride-momentum accumulator at
//!   `0x80053940..0x80053E60`, the spawn-slot counter family at
//!   `0x8005FD20..0x8005FFB0`, the event-flag/timer leaves at
//!   `0x800564F0..0x80057860`, and the record initialisers and release wrappers
//!   at `0x8005DC20..0x8005E030`; start at [`da_pl_base_clear_cc_player_rev`] (the accumulator
//!   reset) or read `docs/COVERAGE_WAVE91_PLAYER.md`. Wave 92 adds the
//!   `daFireBall` state-descriptor installer at `0x800414E0`, its four hit and
//!   animation helpers at `0x80040DE0..0x80040F70`, the dokan/lift-ice
//!   sub-object builders at `0x80042480..0x80045710`, the `+0x30` chain leaves
//!   at `0x80044FF0..0x80045D00`, and the actor constructor/destructor pair
//!   with the mode-2 reset hook at `0x800460D0..0x80046FC0`; start at
//!   [`sinit_d_a_fireball_base_cpp`] or read `docs/COVERAGE_WAVE92_PLAYER.md`. Wave 97 closes
//!   the bucket: the thirty-five remaining shared-handler getters of the
//!   `0x80044940` / `0x80047270..0x80047380` / `0x8004D6F0..0x8004D810` runs,
//!   the `0x80045A10` fireball/track builder, and the two effect drivers at
//!   `0x800410F0` and `0x80047F10`; start at [`hash_efa42_b69_2145_e248`] or read
//!   `docs/COVERAGE_WAVE97_PLAYER.md`. Wave 98 adds the `0x800556F0` terrain
//!   probe, the `0x80055810..0x80055EF0` edge/ceiling band helpers, the firework
//!   volley and its four-state celebration driver at
//!   `0x8005C2B0..0x8005C6D0`, the frame-record compiler at
//!   `0x8005D100..0x8005DDC0`, the two `0x8005E6xx` thunks, and the
//!   spawn-slot reserve/release pair at `0x8005ED90..0x8005FE30`; start at
//!   [`da_pl_base_check_disp_side_lemit`] or read `docs/COVERAGE_WAVE98_PLAYER.md`. Wave 103 adds the
//!   per-frame motion integrator at `0x80054F80..0x800573F0` (vertical-velocity
//!   selection, the ground/water classifier, the target-slope latch and the two
//!   rotated-offset builders), the effect-slot inserters `0x80058B20` /
//!   `0x80058EE0`, and the remaining HUD/spawn bookkeeping leaves at
//!   `0x8005BFD0..0x8005F5C0`; start at [`da_pl_base_check_water`] or read
//!   `docs/COVERAGE_WAVE103_PLAYER.md`. Wave 106 closes the `0x80040000`
//!   bucket: the eight `0x802DCBFC` pointer-to-member forwarders
//!   `0x800408F0..0x8004DB00`, the `+0x3E0` presence-mask driver
//!   [`player_ride_check`], the nine-record attachment-ring builder
//!   [`make_line_data`], and the ground-speed damper [`da_pl_base_slip_action_move`]; start at
//!   [`player_ride_check`] or read `docs/COVERAGE_WAVE106_PLAYER.md`. Wave 109 closes
//!   the `0x80050000` bucket: the per-frame input-mask interpreter
//!   [`da_pl_base_check_bg_cross`], the two anchor/steering helpers
//!   [`da_pl_base_check_inside_cross_bg`]/[`da_pl_base_calc_head_attention_angle`], the 37-entry `daPlBase_c` state table
//!   [`sinit_d_a_player_base_cpp`], and the two spawn-placement passes
//!   [`da_py_demo_mng_execute_goal_demo_pole`]/[`da_py_mng_create_course_init`]; start at [`da_pl_base_check_bg_cross`] or read
//!   `docs/COVERAGE_WAVE109_PLAYER.md`.
//! * the **character-change select lifecycle** (REL `d_basesNP`) - the last
//!   untranslated teardown, preview-application and animation calls around the
//!   character-select screen. Addresses `0x80601BE0..0x80602FF0` on the
//!   canonical synthetic base `0x80600000`.
//!
//! The three clusters share no data. They meet here only because each is "the
//! player" of its own subsystem. The two leaf byte helpers used when reading
//! actor fields (`0x800483F0`, `0x8004DE30`) live in
//! [`crate::runtime::cpp`].
//!
//! ## Sequence-player table (`0x80270000..0x80270B80`)
//!
//! | address | size | Rust | plain-English role |
//! |---|---|---|---|
//! | `0x80270000` | 48 B | [`nw4r_snd_detail_player_heap_create`] | reserve a 32-byte-aligned pool window |
//! | `0x80270060` | 136 B | [`nw4r_snd_detail_player_heap_clear`] | flush the pool range and rewind its cursor |
//! | `0x80270120` | 128 B | [`nw4r_snd_remote_speaker_ctor`] | construct one slot (two `OSAlarm`s) |
//! | `0x802701A0` | 192 B | [`nw4r_snd_remote_speaker_setup`] | start a slot (request 1, notify old callback) |
//! | `0x80270260` | 172 B | [`nw4r_snd_remote_speaker_shutdown`] | stop a slot (request 3, notify old callback) |
//! | `0x80270330` | 192 B | [`nw4r_snd_remote_speaker_update`] | dispatch a pending request 1/2/3 |
//! | `0x80270410` | 776 B | [`nw4r_snd_remote_speaker_update_stream_data`] | per-frame slot update + alarm edges |
//! | `0x80270720` | 268 B | [`nw4r_snd_remote_speaker_speaker_on_callback`] | completion A: apply result, clear busy |
//! | `0x80270830` | 232 B | [`nw4r_snd_remote_speaker_speaker_play_callback`] | completion B: apply result, clear busy |
//! | `0x80270A10` | 72 B | [`nw4r_snd_remote_speaker_continue_alarm_handler`] | alarm A handler (lock + get user data) |
//! | `0x80270A60` | 112 B | [`nw4r_snd_remote_speaker_interval_alarm_handler`] | alarm B handler: cancel A, clear flags |
//! | `0x80270B70` | 16 B | [`nw4r_snd_detail_remote_speaker_manager_get_remote_speaker`] | slot address = table + indexÂ·0xA8 + 0x38 |
//! | `0x80270B80` | 156 B | [`nw4r_snd_detail_remote_speaker_manager_setup`] | start the periodic table tick |
//!
//! ## Gameplay player actor (`0x8004A2C0..0x80057AD0`)
//!
//! | address | size | Rust | plain-English role |
//! |---|---|---|---|
//! | `0x80048C40` | 40 B | [`da_pl_base_set_vs_pl_hip_attack_effect`] | spawn `Wm_mr_misshit` at the actor position |
//! | `0x8004B160` | 52 B | [`da_pl_base_check_saka_reverse`] | "nearly stopped" predicate (speed + ground bit) |
//! | `0x8004B1A0` | 28 B | [`da_pl_base_is_saka`] | bit 7 of the `+0x10D8` flag word |
//! | `0x8004B1C0` | 84 B | [`da_pl_base_is_slip_saka`] | flag bit plus "animation id != 10" |
//! | `0x8004B290` | 96 B | [`da_pl_base_check_slip`] | fast-animation predicate plus vtable `+0x398` |
//! | `0x8004B2F0` | 144 B | [`da_pl_base_check_crouch_slip`] | gated variant of the fast-animation predicate |
//! | `0x8004B380` | 224 B | [`da_pl_base_check_slip_end_key`] | movement-state / animation composite |
//! | `0x8004B460` | 88 B | [`da_pl_base_get_slip_max_speed_f`] | signed animation rate (`Â±4.0`) |
//! | `0x8004B4C0` | 88 B | [`da_pl_base_get_saka_max_speed_ratio`] | animation-rate table `0x802EE978` |
//! | `0x8004B520` | 88 B | [`da_pl_base_get_saka_stop_accele`] | animation-rate table `0x802EE9B4` |
//! | `0x8004B580` | 88 B | [`da_pl_base_get_saka_move_accele`] | animation-rate table `0x802EE9F0` |
//! | `0x8004B5E0` | 88 B | [`da_pl_base_get_ice_saka_slip_off_speed`] | animation-rate table `0x802EEA2C` |
//! | `0x8004B640` | 232 B | [`da_pl_base_set_sand_move_speed`] | clamp horizontal speed from the movement state |
//! | `0x8004B9A0` | 176 B | [`da_pl_base_simple_move_speed_set`] | apply the movement scale to vertical speed |
//! | `0x8004BA50` | 112 B | [`da_pl_base_grand_power_set`] | choose the horizontal-speed branch |
//! | `0x8004BAC0` | 440 B | [`da_pl_base_slip_power_set`] | horizontal-speed dispatcher |
//! | `0x8004C0D0` | 264 B | [`hash_3_a727_b0_e_e5009_cd8`] | copy the pose block selected by the model variant |
//! | `0x8004C1E0` | 292 B | [`da_pl_base_ice_power_change`] | scale the animation rate from the pose state |
//! | `0x8004C480` | 108 B | [`da_pl_base_gravity_set`] | choose the ground/air speed source |
//! | `0x8004C560` | 184 B | [`da_pl_base_set_button_jump_gravity`] | landing-speed table (stride `0x14`) |
//! | `0x8004C620` | 220 B | [`da_pl_base_set_normal_jump_gravity`] | landing-speed table (stride `0x18`) |
//! | `0x8004C700` | 116 B | [`hash_7_cc1596_c_3_a264_c7_d`] | speed-ramp transfer curve |
//! | `0x8004CB30` | 220 B | [`da_pl_base_set_land_smoke_effect`] | landing-smoke dispatcher |
//! | `0x8004CC10` | 272 B | [`da_pl_base_set_land_smoke_effect_light`] | landing smoke with terrain scale |
//! | `0x8004CF20` | 164 B | [`da_pl_base_set_slip_smoke_effect`] | slip-smoke effect |
//! | `0x8004D040` | 456 B | [`da_pl_base_set_turn_smoke_effect`] | turn effect and turn-sound table |
//! | `0x8004D260` | 236 B | [`da_pl_base_set_run_foot_effect`] | terrain foot-effect spawner |
//! | `0x8004D350` | 444 B | [`da_pl_base_set_sand_effect`] | sand splash / quicksand / sand dive |
//! | `0x8004D510` | 140 B | [`da_pl_base_set_sand_jump_effect`] | sand-dive position guard |
//! | `0x80056C70` | 60 B | [`da_pl_base_on_status`] | set an event flag |
//! | `0x80056CB0` | 60 B | [`da_pl_base_off_status`] | clear an event flag |
//! | `0x80056CF0` | 68 B | [`da_pl_base_is_status`] | test an event flag |
//! | `0x80057650` | 76 B | [`da_pl_base_get_speed_data`] | model-variant float block |
//! | `0x800577D0` | 64 B | [`da_pl_base_set_z_position_direct`] | set the actor Z position and a flag |
//! | `0x80057820` | 60 B | [`da_pl_base_set_jump_add_speed_f`] | clamp and store a player float |
//! | `0x800578D0` | 164 B | [`da_pl_base_set_delay_help_jump`] | slip predicate |
//! | `0x800579C0` | 268 B | [`hash_6_ee3_e681_5_ce4_ae53`] | shared slip/skid starter |
//! | `0x80057AD0` | 84 B | [`da_pl_base_check_jump_trigger`] | slip availability predicate |
//! | `0x8004BF00` | 128 B | [`da_pl_base_get_power_change_type`] | three-way pose state from `+0x10D4` |
//! | `0x8004BF80` | 336 B | [`hash_40536_d1_e_9_e6_f1_c48`] | copy one of three nine-float pose blocks |
//! | `0x8004C4F0` | 100 B | [`da_pl_base_set_jump_gravity`] | choose the landing-speed branch |
//! | `0x8004CD20` | 92 B | [`da_pl_base_set_sand_funsui_land_effect`] | state-7 check plus `Wm_mr_spsmoke` |
//! | `0x8004CD80` | 120 B | [`da_pl_base_set_start_jump_effect`] | landing effect dispatch |
//! | `0x8004CE00` | 100 B | [`da_pl_base_set_land_jump_effect`] | alternate landing effect dispatch |
//! | `0x8004CE70` | 176 B | [`da_pl_base_set_slip_on_water_effect`] | foot-water effect |
//! | `0x8004CFD0` | 100 B | [`da_pl_base_set_brake_smoke_effect`] | brake-smoke effect |
//! | `0x8004D210` | 76 B | [`da_pl_base_fade_out_turn_effect`] | one-shot interface teardown |
//! | `0x8004D5A0` | 28 B | [`da_pl_base_set_sound_ply_mode`] | preview-id lookup |
//! | `0x8004A2C0` | 136 B | [`da_pl_base_update_funsui_pos`] | conditional X/Y copy through an interface |
//! | `0x8004A400` | 204 B | [`da_pl_base_initialize_state_funsui`] | cancel state and notify owner |
//! | `0x8004A4D0` | 60 B | [`da_pl_base_finalize_state_funsui`] | clear flag and request movement mode 4 |
//! | `0x8004A830` | 144 B | [`da_pl_base_initialize_state_cloud`] | reset motion and start effect |
//! | `0x8004A8C0` | 88 B | [`da_pl_base_finalize_state_cloud`] | clear ride/effect state |
//! | `0x8004A920` | 296 B | [`da_pl_base_update_cloud_move`] | copy a linked actor's transform |
//! | `0x8004AC10` | 124 B | [`da_pl_base_demo_anm_boss_set_up`] | one-shot interface effect |
//! | `0x8004AD90` | 388 B | [`da_pl_base_demo_anm_boss_attention`] | ground probe and effect choice |
//! | `0x8004B730` | 624 B | [`da_pl_base_move_speed_set`] | horizontal-speed target dispatcher |
//! | `0x8004BC80` | 636 B | [`da_pl_base_normal_power_set`] | animation rate from pose and speed |
//! | `0x8004C310` | 320 B | [`da_pl_base_air_power_set`] | alternate animation-rate table |
//! | `0x8004C780` | 524 B | [`da_pl_base_calc_wind_speed`] | knockback/slide accumulator |
//! | `0x8004CA60` | 208 B | [`da_pl_base_set_slip_se`] | state-indexed sound selection |
//! | `0x8004D5C0` | 300 B | [`da_pl_base_set_foot_sound`] | state-indexed effect after damage |
//! | `0x8004DB40` | 432 B | [`da_pl_base_is_demo_type`] | damage/state mode dispatcher |
//! | `0x8004DD00` | 108 B | [`da_pl_base_is_demo`] | primary damage modes |
//! | `0x8004DD70` | 108 B | [`da_pl_base_is_control_demo_all`] | secondary damage modes |
//! | `0x8004DDE0` | 80 B | [`da_pl_base_is_demo_all`] | any damage mode |
//! | `0x8004F1C0` | 116 B | [`da_pl_base_demo_dokan_move_x`] | move X toward a target and test |
//! | `0x8004F240` | 24 B | [`da_pl_base_demo_dokan_move_y`] | move Y toward an offset target |
//! | `0x8004F260` | 152 B | [`da_pl_base_is_enable_dokan_in_status`] | no active damage/effect flag |
//! | `0x8004F670` | 140 B | [`da_pl_base_init_demo_out_dokan`] | reset motion and stop effect |
//! | `0x8004F700` | 60 B | [`da_pl_base_end_demo_out_dokan`] | clear two event flags |
//!
//! ## Wave-14 attack and character-change handlers (`0x800480D0..0x8004E980`)
//!
//! These 25 bodies were checked against `work/dol/main.elf`. Where Ghidra prints
//! a call without arguments (`0x8005F900`, `0x80047EE0`) the raw register setup
//! is documented on the Rust function.
//!
//! | address | size | Rust | plain-English role |
//! |---|---|---|---|
//! | `0x800480D0` | 152 B | [`da_pl_base_initialize_state_slip`] | attack effect `0x16` |
//! | `0x80048170` | 68 B | [`da_pl_base_finalize_state_slip`] | clear pose flags `0x30`/`0x97` |
//! | `0x80048410` | 152 B | [`da_pl_base_set_slip_action_to_stoop`] | attack effect `0x18` |
//! | `0x800484B0` | 160 B | [`da_pl_base_set_slip_action_to_end`] | attack effect `0x17` |
//! | `0x80048550` | 72 B | [`da_pl_base_set_slip_action_end`] | land into the `0x17` attack |
//! | `0x800485A0` | 136 B | [`da_pl_base_set_slip_action_view_limit_end`] | `0x17` attack with state gate |
//! | `0x800488F0` | 368 B | [`da_pl_base_change_action_slip_end`] | ground-direction turn handler |
//! | `0x80048A60` | 292 B | [`da_pl_base_check_turn`] | turn-effect predicate |
//! | `0x80048BA0` | 96 B | [`da_pl_base_set_turn_end`] | restart the turn animation |
//! | `0x80048D70` | 152 B | [`da_pl_base_set_hip_attack_drop_effect`] | `Wm_mr_drop` effect |
//! | `0x80048E10` | 36 B | [`da_pl_base_set_hip_block_break`] | pose-dependent flag `0xC4` |
//! | `0x80048E40` | 104 B | [`da_pl_base_set_hip_attack_ready`] | attack effect `0x10` |
//! | `0x8004DE50` | 140 B | [`da_pl_base_on_demo`] | set the character bit in mask B |
//! | `0x8004DEE0` | 140 B | [`da_pl_base_off_demo`] | clear the character bit in mask B |
//! | `0x8004DF70` | 204 B | [`da_pl_base_change_next_scene`] | announce the active character |
//! | `0x8004E050` | 164 B | [`da_pl_base_stop_other`] | release the character hold |
//! | `0x8004E100` | 156 B | [`da_pl_base_play_other`] | re-apply the character hold |
//! | `0x8004E1A0` | 120 B | [`da_pl_base_change_normal_action`] | reset the animation interface |
//! | `0x8004E220` | 88 B | [`da_pl_base_check_time_out`] | page/actor readiness predicate |
//! | `0x8004E290` | 196 B | [`da_pl_base_change_demo_state`] | apply an interface or damage |
//! | `0x8004E360` | 240 B | [`da_pl_base_execute_demo_state`] | per-frame character-change state |
//! | `0x8004E450` | 104 B | [`da_pl_base_initialize_state_demo_none`] | begin the character-change delay |
//! | `0x8004E710` | 140 B | [`da_pl_base_execute_state_demo_start_wait`] | confirm the character slot |
//! | `0x8004E920` | 84 B | [`da_pl_base_get_water_dokan_center_offset`] | drop-height helper |
//! | `0x8004E980` | 156 B | [`da_pl_base_init_demo_in_dokan`] | finish the character change |
//!
//! ## Wave-39 effect-record binders and movement-bit stubs (`0x800534B0..0x8005D090`)
//!
//! Thirty bodies from the `0x8005xxxx` bucket: the five effect-record binders
//! and record-mode writers around [`da_pl_base_set_cc_at_body`], the `+0x394`/`+0x398`
//! countdown, the `+0x10D4` history shift register, the movement-state reset
//! dispatcher [`da_pl_base_bg_check`], the `+0x250`-table predicate, the indexed
//! scale-table reader, the `+0x2CC` request-pair copy, the mask-table flag
//! test, two slot-array leaves, and eight `0x8005E4xx` movement-bit stubs.
//!
//! | address | size | Rust | plain-English role |
//! |---|---|---|--->
//! | `0x800534B0` | 144 B | [`da_pl_base_init_collision`] | bind two words into the five effect records |
//! | `0x80053600` | 80 B | [`da_pl_base_clear_cc_data`] | reset the five effect records |
//! | `0x800536A0` | 8 B | [`da_pl_base_set_cc_at_slip`] | five-frame effect pose |
//! | `0x80053740` | 92 B | [`da_pl_base_set_cc_at_star`] | seed `+0x1191` and the `+0x136C` shadow copy |
//! | `0x800537A0` | 8 B | [`da_pl_base_set_cc_at_cannon`] | seventeen-frame effect pose |
//! | `0x800537B0` | 296 B | [`da_pl_base_entry_collision`] | mirror run state into the five records |
//! | `0x800540F0` | 196 B | [`da_pl_base_calc_reduction_scale`] | three-state `+0x394` timer dispatcher |
//! | `0x800541C0` | 32 B | [`da_pl_base_get_reduction_model_scale`] | symmetric three-float fill |
//! | `0x800541E0` | 12 B | [`da_pl_base_set_no_hit_player`] | store the `+0x3A8`/`+0x3AC` pair |
//! | `0x800541F0` | 44 B | [`da_pl_base_update_no_hit_player`] | count down `+0x3AC`, then clear `+0x3A8` |
//! | `0x80054230` | 68 B | [`da_pl_base_set_hip_attack_damage_player`] | raise flag `0x23` and store `+0x1010` |
//! | `0x800542D0` | 36 B | [`da_pl_base_calc_no_hit_obj_bg_timer`] | count down `+0x1124`, then clear `+0x240` |
//! | `0x80054300` | 104 B | [`da_pl_base_set_old_bg_cross`] | shift the 11-word history register |
//! | `0x80054370` | 104 B | [`da_pl_base_clear_bg_check_info`] | clear flags and re-seed the history tail |
//! | `0x800543E0` | 252 B | [`da_pl_base_bg_check`] | movement-state reset dispatcher |
//! | `0x80054EF0` | 140 B | [`da_pl_base_is_carry_obj_bg_carried`] | indexed-entry predicate over the `+0x250` table |
//! | `0x800552D0` | 84 B | [`da_pl_base_get_water_check_pos_y`] | speed plus the indexed scale table |
//! | `0x80055530` | 232 B | [`da_pl_base_check_damage_bg`] | copy the `+0x2CC` pair into `+0x1148`/`+0x1149` |
//! | `0x80055620` | 208 B | [`da_pl_base_set_bg_damage`] | consume the `+0x1148`/`+0x1149` request pair |
//! | `0x800557E0` | 36 B | [`da_pl_base_check_bg_cross_wall`] | flag-word mask test from the `0x8042BAE8` table |
//! | `0x8005D050` | 64 B | [`da_py_demo_mng_set_course_out_list`] | publish a byte into the first empty `+0x70` slot |
//! | `0x8005D090` | 40 B | [`da_py_demo_mng_check_demo_no`] | value matches the `+0x60` word |
//! | `0x8005E4C0` | 12 B | [`d_ac_py_key_trigger_a`] | movement bit `0x800` of `+0x06` |
//! | `0x8005E4D0` | 12 B | [`d_ac_py_key_button_cross`] | low nibble of `+0x04` |
//! | `0x8005E4F0` | 12 B | [`d_ac_py_key_button_up`] | movement bit `0x2` of `+0x04` |
//! | `0x8005E500` | 12 B | [`d_ac_py_key_button_down`] | movement bit `0x1` of `+0x04` |
//! | `0x8005E510` | 12 B | [`d_ac_py_key_button_left`] | movement bit `0x8` of `+0x04` |
//! | `0x8005E520` | 12 B | [`d_ac_py_key_button_right`] | movement bit `0x4` of `+0x04` |
//! | `0x8005E540` | 12 B | [`d_ac_py_key_trigger_down`] | movement bit `0x1` of `+0x06` |
//! | `0x8005E550` | 12 B | [`d_ac_py_key_trigger_left`] | movement bit `0x8` of `+0x06` |
//!
//! ## Wave-49 player leaves and interface wrappers (`0x80056370..0x8005E610`)
//!
//! Thirty bodies: the `+0x1088` scratch-word rotate and the event-flag
//! predicate that guards the four `+0xDEC` interface dispatch wrappers, the two
//! saturating counter bytes, the `+0x3B0` bit/slot writer, the two sub-object
//! comparators, the `0x8005DC..` 12-byte table initialisers, and seven
//! movement-bit leaves. See `docs/COVERAGE_WAVE49_PLAYER.md`.
//!
//! | address | size | Rust | plain-English role |
//! |---|---|---|---|
//! | `0x80057C80` | 64 B | [`da_pl_base_clear_follow_mame_kuribo`] | clear flag `0xAC`, rotate `+0x1084` into `+0x1088` |
//! | `0x80057CC0` | 8 B | [`da_pl_base_get_follow_mame_kuribo`] | return the `+0x1088` scratch word |
//! | `0x80057CD0` | 88 B | [`da_pl_base_is_mask_draw`] | both event flags `0x53`/`0x64` clear |
//! | `0x80057D70` | 144 B | [`da_pl_base_update_ride_nat`] | gate flag `0x58` on `0x59` and two speeds |
//! | `0x80057E00` | 104 B | [`da_pl_base_is_sound_off`] | playback-blocked predicate (`0x75`/`0xB5`) |
//! | `0x80057E70` | 96 B | [`da_pl_base_start_sound_player_80057e70`] | dispatch interface slot `+0x24` |
//! | `0x80057EE0` | 112 B | [`da_pl_base_start_sound_player`] | dispatch interface slot `+0x30` |
//! | `0x80057F60` | 96 B | [`da_pl_base_hold_sound_player_80057f60`] | dispatch interface slot `+0x28` |
//! | `0x80057FD0` | 112 B | [`da_pl_base_hold_sound_player_80057fd0`] | dispatch interface slot `+0x34` |
//! | `0x80058110` | 96 B | [`da_pl_base_start_foot_sound_player`] | spawn an effect at `|+0x10C|` |
//! | `0x800581A0` | 12 B | [`da_pl_base_clear_tread_count`] | clear counter byte `+0x1080` |
//! | `0x800581B0` | 32 B | [`da_pl_base_calc_tread_count`] | bump counter `+0x1080` up to a limit |
//! | `0x80058250` | 12 B | [`da_pl_base_clear_combo_count`] | clear counter byte `+0x1082` |
//! | `0x80058260` | 32 B | [`da_pl_base_calc_combo_count`] | bump counter `+0x1082` up to a limit |
//! | `0x80056370` | 68 B | [`da_pl_base_set_bg_press_req`] | set a `+0x3B0` bit and its `+0x3B8` slot |
//! | `0x800565A0` | 64 B | [`da_pl_base_is_enable_press_ud`] | `+0x244`/`+0x248` sub-objects differ |
//! | `0x800565E0` | 64 B | [`da_pl_base_is_enable_press_lr`] | `+0x254`/`+0x250` sub-objects differ |
//! | `0x8005DBE0` | 64 B | [`d_py_mdl_base_hio_dtor`] | release `this` when `destroy` is positive |
//! | `0x8005DC40` | 60 B | [`d_py_mdl_base_hio_get_value`] | pick an `f32` component by index |
//! | `0x8005DCA0` | 40 B | [`d_py_anm_hio_reset_param`] | seed one 12-byte entry from a 36-byte record |
//! | `0x8005DCD0` | 96 B | [`d_py_anm_main_hio_ctor`] | clear then re-seed 177 entries |
//! | `0x8005DD30` | 80 B | [`d_py_anm_main_hio_reset_param`] | seed 177 entries with their index |
//! | `0x8005DD80` | 52 B | [`d_py_model_hio_ctor`] | construct an entry with slot `0` |
//! | `0x8005E460` | 32 B | [`d_ac_py_key_off_status`] | clear movement bit `n` of `+0x12` |
//! | `0x8005E480` | 32 B | [`d_ac_py_key_clear_all_key`] | clear movement halfwords and flags |
//! | `0x8005E4A0` | 28 B | [`d_ac_py_key_clear_cross_key`] | clear bits `0x4`/`0x8` of `+0x04`/`+0x06` |
//! | `0x8005E560` | 12 B | [`d_ac_py_key_trigger_right`] | movement bit `0x4` of `+0x06` |
//! | `0x8005E570` | 12 B | [`d_ac_py_key_trigger_two`] | movement bit `0x100` of `+0x06` |
//! | `0x8005E580` | 12 B | [`d_ac_py_key_button_two`] | movement bit `0x100` of `+0x04` |
//! | `0x8005E610` | 12 B | [`d_ac_py_key_button_dush`] | movement bit `0x200` of `+0x04` |
//!
//! ## Wave-63 four-slot manager and attribute leaves (`0x8005C930..0x8005E9A0`)
//!
//! Twenty-nine bodies. The manager group is a state machine over the four
//! gameplay players: a presence-bit byte in SDA (`0x80429CA8`), the slot
//! lookup `0x8005FB90`, the state word at `+0x08`, and the cached busy-slot
//! index at `+0x8C`. The attribute group reads or writes the movement-flag
//! halfwords at `+0x04`/`+0x06`/`+0x0C..+0x10`, and ends with the type-`0xE`
//! spawn wrapper. See `docs/COVERAGE_WAVE63_PLAYER.md`.
//!
//! | address | size | Rust | plain-English role |
//! |---|---|---|---|
//! | `0x8005C930` | 160 B | [`da_py_demo_mng_start_control_demo_all`] | "no present slot is blocked" |
//! | `0x8005CA50` | 120 B | [`da_py_demo_mng_end_control_demo_all`] | notify every present slot |
//! | `0x8005CAD0` | 136 B | [`da_py_demo_mng_get_control_demo_player_num`] | count slots in damage mode `4` |
//! | `0x8005CB60` | 12 B | [`da_py_demo_mng_set_boss_down_player_no`] | write both manager limit words |
//! | `0x8005CB70` | 140 B | [`da_py_demo_mng_on_land_stop_req`] | clear flag `0x5F` on unblocked slots |
//! | `0x8005CC00` | 208 B | [`da_py_demo_mng_start_control_demo_land_player`] | "all slots ready" with mode check |
//! | `0x8005CCD0` | 252 B | [`hash_24_db397_c_f4_dd5_a39`] | apply a state request `0..=4` |
//! | `0x8005CDD0` | 124 B | [`da_py_demo_mng_is_land_all`] | "some present slot is still busy" |
//! | `0x8005CE50` | 120 B | [`da_py_demo_mng_undef_8005_ce50`] | send a selector to every slot |
//! | `0x8005CED0` | 216 B | [`da_py_demo_mng_execute_start_toride`] | cache busy slot, advance `1` -> `2` |
//! | `0x8005CFB0` | 160 B | [`da_py_demo_mng_execute_end_toride`] | per-frame manager tick |
//! | `0x8005D0C0` | 8 B | [`da_py_demo_mng_get_next_demo_no`] | read the manager word at `+0x64` |
//! | `0x8005D0D0` | 36 B | [`da_py_demo_mng_turn_next_demo_no`] | shift the `+0x60..+0x6C` history |
//! | `0x8005E6E0` | 4 B | [`d_ac_py_key_trigger_jump_base`] | thunk: bit `0x100` of `+0x06` |
//! | `0x8005E6F0` | 72 B | [`d_ac_py_key_trigger_jump`] | set `+0x19` on that bit |
//! | `0x8005E740` | 40 B | [`d_ac_py_key_button_jump`] | tri-state mode from `+0x12` |
//! | `0x8005E770` | 4 B | [`d_ac_py_key_button_yoshi_jump`] | thunk: bit `0x100` of `+0x04` |
//! | `0x8005E780` | 8 B | [`d_ac_py_key_trigger_shake_jump`] | read the `+0x17` byte |
//! | `0x8005E790` | 16 B | [`d_ac_py_key_clear_shake_jump`] | clear the `+0x17`/`+0x18` pair |
//! | `0x8005E7A0` | 132 B | [`d_ac_py_key_button_walk`] | attribute test with matched side |
//! | `0x8005E830` | 4 B | [`d_ac_py_key_button_crouch`] | thunk: bit `0x1` of `+0x04` |
//! | `0x8005E840` | 68 B | [`d_ac_py_key_button_hip_attack`] | low-bit test when `0xE` is clear |
//! | `0x8005E890` | 24 B | [`d_ac_py_key_button_door`] | bit `0x2` test when `0xC` is clear |
//! | `0x8005E8B0` | 92 B | [`d_ac_py_key_trigger_jump_buf`] | scan up to ten record words |
//! | `0x8005E910` | 32 B | [`d_ac_py_key_on_demo_button`] | OR bits into `+0x0C` |
//! | `0x8005E930` | 36 B | [`d_ac_py_key_off_demo_button`] | clear bits in `+0x0C` |
//! | `0x8005E960` | 32 B | [`d_ac_py_key_on_demo_trigger`] | OR bits into `+0x0E` |
//! | `0x8005E980` | 24 B | [`d_ac_py_key_on_demo_shake`] | store `1` at `+0x10` |
//! | `0x8005E9A0` | 184 B | [`da_py_mng_create_yoshi`] | spawn type `0xE` and bind a source |
//!
//! ## Wave-74 carry/throw manager (`0x8005B0F0..0x8005C210`)
//!
//! Twenty-six bodies. The manager is one heap object published in SDA
//! `0x80429C94`; it reserves up to four actor slot ids and drives the
//! carry/throw phases through the word at `+0x04` and the phase at `+0x08`.
//! See `docs/COVERAGE_WAVE74_PLAYER.md`.
//!
//! | address | size | Rust | plain-English role |
//! |---|---|---|---|
//! | `0x8005B0F0` | 92 B | [`s_f_state_virtual_id_da_pl_base_dtor`] | release, optional free |
//! | `0x8005B230` | 224 B | [`s_f_state_virtual_id_da_pl_base_super_id`] | five-probe `+0x30` chain walk |
//! | `0x8005B310` | 136 B | [`s_f_state_id_da_pl_base_is_same_name`] | compare name suffixes after `:` |
//! | `0x8005B3A0` | 64 B | [`da_py_demo_mng_ctor`] | construct and publish the manager |
//! | `0x8005B3E0` | 72 B | [`da_py_demo_mng_dtor`] | clear the SDA pointer, optional free |
//! | `0x8005B430` | 52 B | [`da_py_demo_mng_init_stage`] | re-initialise, `+0x80 = -1` |
//! | `0x8005B470` | 36 B | [`da_py_demo_mng_init_course_in`] | invalidate the four slot ids |
//! | `0x8005B4A0` | 176 B | [`da_py_demo_mng_init`] | initialise every field |
//! | `0x8005B550` | 96 B | [`da_py_demo_mng_update`] | per-frame state dispatch |
//! | `0x8005B5C0` | 12 B | [`da_py_demo_mng_set_demo_mode`] | write the state pair |
//! | `0x8005B5D0` | 52 B | [`da_py_demo_mng_release_demo_mode`] | notify slots, idle the manager |
//! | `0x8005B610` | 20 B | [`da_py_demo_mng_is_demo_mode_8005b610`] | state-word equality test |
//! | `0x8005B630` | 88 B | [`da_py_demo_mng_is_demo_mode_8005b630`] | state-pair equality test |
//! | `0x8005B690` | 12 B | [`da_py_demo_mng_delete_not_goal_player`] | arm the `0x50`-tick timer |
//! | `0x8005B6A0` | 216 B | [`da_py_demo_mng_calc_not_goal_player`] | timer expiry: release carried actors |
//! | `0x8005B780` | 68 B | [`da_py_demo_mng_set_goal_demo_list`] | reserve the first empty slot id |
//! | `0x8005B7D0` | 60 B | [`da_py_demo_mng_is_goal_all_entry_player`] | occupied count matches `+0x1C` |
//! | `0x8005B810` | 32 B | [`da_py_demo_mng_stop_bgm_goal_demo`] | one-shot sound cue |
//! | `0x8005B840` | 84 B | [`da_py_demo_mng_get_pole_below_player`] | slot id stored before this one |
//! | `0x8005BCF0` | 108 B | [`da_py_demo_mng_execute_goal_demo_pole_down`] | phase 1: raise flag `0x67` |
//! | `0x8005BD60` | 208 B | [`da_py_demo_mng_execute_goal_demo_jump_check`] | phase 2: wait for a released slot |
//! | `0x8005BE30` | 216 B | [`da_py_demo_mng_execute_goal_demo_jump`] | phase 3: hand slots back one by one |
//! | `0x8005BF10` | 180 B | [`da_py_demo_mng_execute_goal_demo_land`] | phase 4: wait for flag `0x6A` |
//! | `0x8005C090` | 156 B | [`da_py_demo_mng_execute_goal_demo`] | dispatch the phase handler |
//! | `0x8005C1A0` | 112 B | [`da_py_demo_mng_set_goal_demo_run_castle`] | idle the state, raise flag `0x6D` |
//! | `0x8005C210` | 160 B | [`da_py_demo_mng_is_all_player_goal_in`] | "a slot finished with `0x6E`" |
//!
//! ## Wave-103 motion integrator, effect inserters and HUD leaves (`0x80054F80..0x8005F5C0`)
//!
//! Seventeen bodies closing the `0x80050000` bucket. Seven form the per-frame
//! motion integrator, two are the effect-slot inserters around the `+0x74`
//! array, one is the slot-order shuffle, one the two-window history push, and
//! six are the HUD/spawn bookkeeping leaves. See
//! `docs/COVERAGE_WAVE103_PLAYER.md`.
//!
//! | address | size | Rust | plain-English role |
//! |---|---|---|---|
//! | `0x80054F80` | 820 B | [`da_pl_base_post_bg_cross`] | pick `+0xEC` and the airborne cue |
//! | `0x80055330` | 512 B | [`da_pl_base_check_water`] | ground/water classification bits |
//! | `0x80055900` | 252 B | [`da_pl_base_rev_side_limit_common`] | latch a target through the slope ratio |
//! | `0x80055FF0` | 880 B | [`da_pl_base_check_display_out_dead`] | depth and edge band enforcement |
//! | `0x80056620` | 720 B | [`da_pl_base_check_press_bg`] | multi-hit acceptance predicate |
//! | `0x80056E40` | 888 B | [`da_pl_base_calc_player_speed_xy`] | horizontal speed integration |
//! | `0x800571C0` | 552 B | [`da_pl_base_pos_move_angle_penguin`] | rotated offset from a slope |
//! | `0x800573F0` | 600 B | [`da_pl_base_pos_move_angle_player`] | signed speed cap and slope rotation |
//! | `0x80058B20` | 236 B | [`nm_snd_object_4_start_sound`] | insert into the first free effect slot |
//! | `0x80058EE0` | 332 B | [`nm_snd_object_4_hold_sound`] | reuse or insert an effect slot by key |
//! | `0x80059260` | 48 B | [`s_f_state_id_da_pl_base_execute_state`] | `0x802DCBFC` argument-swap forwarder |
//! | `0x80059290` | 48 B | [`s_f_state_id_da_pl_base_initialize_state`] | second copy of that forwarder |
//! | `0x8005BFD0` | 192 B | [`da_py_demo_mng_execute_goal_demo_kime_wait`] | render bit from the `0x65`/`0x6C` scan |
//! | `0x8005C830` | 256 B | [`da_py_demo_mng_set_zorome_goal`] | repeated-digit page check |
//! | `0x8005D280` | 1064 B | [`da_py_demo_mng_gen_course_in_list`] | shuffle the pending spawn slots |
//! | `0x8005E040` | 624 B | [`d_ac_py_key_update`] | push one sample into both history windows |
//! | `0x8005F5C0` | 696 B | [`da_py_mng_update`] | one-frame slot, target and input update |
//!
//! ## Character-change select lifecycle (`0x80601BE0..0x80602FF0`)
//!
//! These are REL `d_basesNP` evidence addresses on the canonical synthetic base
//! `0x80600000`; they are **not** runtime addresses. See the cluster comment
//! in this section and `docs/REL.md`.
//!
//! | address | size | Rust | plain-English role |
//! |---|---|---|---|
//! | `0x80601CD0` | 64 B | [`object_free_if_flag_80601cd0`] | array-element delete helper |
//! | `0x80601EF0` | 96 B | [`object_destroy_member_and_free_80601ef0`] | delete helper with a member at `+0x18` |
//! | `0x80602C20` | 328 B | [`character_change_select_base_execute_state_on_stage_anime_end_wait`] | apply the selected character preview |
//! | `0x80602EE0` | 180 B | [`character_change_select_base_execute_state_select_start_wait`] | final slot confirmation |
//! | `0x80602FB0` | 64 B | [`character_change_select_base_initialize_state_button_exit_anime_end_wait`] | start the confirm animation |
//! | `0x80602FF0` | 88 B | [`character_change_select_base_execute_state_button_exit_anime_end_wait`] | notify when the layout animation finished |
//!
//! # Why this code exists in the image
//!
//! The sequence-player cluster is the player half of the NintendoWare sound
//! library. `0x803FC990` is
//! the table header in BSS, `0x803FC9C8` (= header + `0x38`) is slot 0, and the
//! stride is `0xA8`. `0x80270AD0` (not translated here) lazily clears and
//! numbers the four slots.
//!
//! ## Slot layout
//!
//! | slot offset | meaning (`// inferred:` from all uses) |
//! |---|---|
//! | `+0x00` | started flag |
//! | `+0x01` | "busy this update" flag |
//! | `+0x02` | enable the parameter scan |
//! | `+0x03` | one-shot pending flag |
//! | `+0x04` | completion callback enabled |
//! | `+0x05` | async operation in flight |
//! | `+0x06` / `+0x07` | alarm A / alarm B armed |
//! | `+0x08` | state (0/2/4/6 idle, 1/3/5 queued) |
//! | `+0x0C` / `+0x10` | request / fallback request |
//! | `+0x14` | 0x20-byte parameter block |
//! | `+0x34` | slot index 0..=3 (also the async handle) |
//! | `+0x38` | completion callback |
//! | `+0x40` / `+0x70` | two `OSAlarm` objects (`0x30` bytes each) |
//! | `+0xA0` | `u64` time-base snapshot |
//!
//! Flow: [`nw4r_snd_remote_speaker_setup`] / [`nw4r_snd_remote_speaker_shutdown`] write a request â†’
//! [`nw4r_snd_remote_speaker_update`] maps it to `0x801E1E20(handle, mode, completion)` â†’ the
//! completion lands in [`nw4r_snd_remote_speaker_speaker_on_callback`] / [`nw4r_snd_remote_speaker_speaker_play_callback`] (or the untranslated
//! `0x80270920`) â†’ the periodic tick (`0x80270B80` â†’ `0x80270C20`) calls
//! [`nw4r_snd_remote_speaker_update`] for every slot and [`nw4r_snd_remote_speaker_update_stream_data`] for slots in state 4.
//!
//! [`nw4r_snd_detail_player_heap_create`] / [`nw4r_snd_detail_player_heap_clear`] are a separate pool pair used by that
//! machinery to stage buffers; they sit in the same function run and are called
//! from the same update path.
//!
//! The gameplay actor cluster is mostly reading: it classifies the actor's pose
//! and speed, copies one of three nine-float pose blocks for callers, clamps
//! `+0x10C`/`+0x110` from the movement state, and in several cases binds the
//! actor's owner index and world position into the shared effect spawners
//! `0x8008FB60` / `0x8008FBA0` / `0x8008FC80`. No renderer state is touched.
//!
//! The character-change select cluster is the tail of the `d_basesNP` screen
//! code that was not part of the wave-2 slice in [`crate::game::bases`]. It
//! covers the delete helpers installed for the screen's 4-element array, the
//! preview-application step, the final slot confirmation, and two layout
//! animation calls. It reads the same select-screen object (`+0x228` interface,
//! `+0x2D8` selected slot, `+0x2D4` preview index) and dispatches state objects
//! by their synthetic-base addresses.
//!
//! # Start here
//!
//! For the sequence player, read [`nw4r_snd_detail_player_heap_create`] first: nine lines, and it
//! introduces the pool header (`+0x0C` aligned start, `+0x10` end, `+0x14`
//! cursor) that [`nw4r_snd_detail_player_heap_clear`] then flushes. Next read [`nw4r_snd_remote_speaker_ctor`] â†’
//! [`nw4r_snd_remote_speaker_setup`] â†’ [`nw4r_snd_remote_speaker_update`] â†’ [`nw4r_snd_remote_speaker_update_stream_data`] for the slot state
//! machine, and finally [`nw4r_snd_detail_remote_speaker_manager_get_remote_speaker`] + [`nw4r_snd_remote_speaker_speaker_on_callback`] to see how a
//! completion callback finds "its" slot.
//!
//! For the gameplay actor, read [`da_pl_base_check_saka_reverse`] first: the smallest predicate,
//! and it shows the float constants and the `+0x2A8` flag byte. Then read
//! [`hash_40536_d1_e_9_e6_f1_c48`], which turns the three-way pose state into a nine-float
//! copy - together they are the clearest description of the actor's pose
//! without touching the renderer. For the wave-3 motion helpers, continue with
//! [`da_pl_base_get_slip_max_speed_f`] (the `Â±4.0` direction scale) and [`da_pl_base_set_sand_move_speed`] (the speed
//! clamp); for effects, [`da_pl_base_set_slip_on_water_effect`] is the complete seven-argument example.
//! Wave 4 starts at [`da_pl_base_slip_power_set`] (the dispatcher that all speed branches
//! pass through), then [`da_pl_base_gravity_set`] â†’ [`da_pl_base_set_button_jump_gravity`] /
//! [`da_pl_base_set_normal_jump_gravity`] for the landing-speed tables. The three event-flag leaves
//! [`da_pl_base_on_status`] / [`da_pl_base_off_status`] / [`da_pl_base_is_status`] explain the gate names
//! used throughout this section.
//!
//! For the wave-91 spawn-slot helpers, read [`da_py_mng_get_entry_num`] first (four handle
//! tests), then [`da_py_mng_get_num_in_game`] (the same handles filtered by the `{0,1,3,2}`
//! character map) and [`da_py_mng_get_scroll_num`] (the occupied-but-idle count). The
//! ride-momentum block starts at [`da_pl_base_clear_cc_player_rev`], is filled by
//! [`da_pl_base_set_cc_player_rev`] and is spent by [`da_pl_base_calc_cc_player_rev`]; [`da_pl_base_set_stamp_player_jump`] is the
//! clearest example of the two-float effect slot `+0x3FC`.
//!
//! For wave 92, read [`sinit_d_a_fireball_base_cpp`] first: it is the four-record
//! `daFireBall` state installer and shows the permutation the compiler applied
//! to every nine-word parameter block. Then [`da_pl_base_ctor`] (the whole actor
//! constructor, and therefore the object map) and [`da_pl_base_dtor`] (the same
//! fields torn down again). [`da_pl_base_post_execute`] is the smallest example of an
//! event-flag reset run.
//!
//! For the select-screen lifecycle, read [`object_free_if_flag_80601cd0`] first (the smallest
//! delete helper), then [`character_change_select_base_initialize_state_button_exit_anime_end_wait`] (one layout animation call), and finally
//! [`character_change_select_base_execute_state_on_stage_anime_end_wait`] to see the full preview-application branch.
//!
//! # The outlined-prologue artefact (important when reading the C)
//!
//! Several sequence-player functions start with `bl 0x802DCD6C`,
//! `bl 0x802DCD68` or `bl 0x802DCD74` and end with `bl 0x802DCDB8` (and
//! friends). Those are **not** logic calls. `0x802DCD40..0x802DCD88` is a
//! family of register-save entry points that share one `blr`, and
//! `0x802DCD8C..0x802DCDD4` is the mirroring restore family:
//!
//! ```text
//! 0x802DCD40  stw r14,-0x48(r11) ... stw r31,-4(r11) ; blr   (save r14..r31)
//! 0x802DCD6C  stw r25,-0x1C(r11) ... stw r31,-4(r11) ; blr   (save r25..r31)
//! 0x802DCDB8  lwz r25,-0x1C(r11) ... lwz r31,-4(r11) ; blr   (restore r25..r31)
//! ```
//!
//! Entering in the middle works because every entry point falls through to the
//! same `blr`. Ghidra mis-models each `stw` as a 4-byte function, and models the
//! `bl` as a call returning a 64-bit value in `r3:r4`; the decompiled `u64`
//! therefore really means "the argument registers are still live". This module
//! omits those spills (they only touch callee-saved registers) and reads the
//! incoming arguments directly. [`nw4r_snd_remote_speaker_update_stream_data`] is the function where this
//! artefact changes the apparent signature.
//!
//! # Dependencies
//!
//! * [`crate::platform`] - big-endian volatile loads/stores and indirect calls.
//!   The host-side layer covers every arity this module needs (`call0` through
//!   `call7`, plus `call_u64`). The only local helpers are `call0_u32`, the
//!   result-preserving form of `platform::call0` (the interrupt lock, manager
//!   pointer and player-table initialiser all return a `u32`), `read_i8` for
//!   sign-extended owner indices, the older actor cluster's `read_f32` /
//!   `write_f32` wrappers, and the two vtable-call helpers `call_actor_slot` /
//!   `call_interface_slot`. `platform` also provides `read_f32` / `write_f32` /
//!   `read_i32`, used by the wave-3 functions.
//! * Everything outside these address ranges is called by absolute address and
//!   is **not** translated here: the OS interrupt/alarm API (`0x801AB2E0`,
//!   `0x801AB540`, `0x801AB5B0`, `0x801AB640`, `0x801ABA70`, `0x801ABA80`,
//!   `0x801B1140`, `0x801B1180`, `0x801B5F80`), the async-op layer
//!   (`0x801E1E20`, `0x801E35F0`, `0x801E3680`), the `memset` wrapper
//!   `0x800046B4`, the pool mutex (`0x801B2E60` / `0x801B2F40` via the manager
//!   pointer `0x8027B5F0`), the streaming range calls (`0x80268C60`,
//!   `0x80268D90`, `0x80268EC0`), the parameter-block builder `0x80227EF0`, and
//!   the sound helpers `0x80270AD0` / `0x80270C20` / `0x80270920` (all three
//!   still untranslated; see the coverage doc).
//! * The audio container decoded by this table lives in
//!   [`crate::resource::archive`] and [`crate::audio::seq`].
//! * The gameplay actor cluster calls untranslated helpers by absolute
//!   address: the effect spawners `0x8008FB60`, `0x8008FBA0`, `0x8008FBF0`,
//!   `0x8008FC40` and `0x8008FC80`, the animation-controller accessors
//!   `0x80070720` / `0x80070760` / `0x800707E0` / `0x80070820`, the
//!   model/transform getter `0x80057650`, the movement-state bit tests
//!   `0x8005E4D0`..`0x8005E520` / `0x8005E610` / `0x8005E6F0` /
//!   `0x8005E740` / `0x8005E7A0`, the movement-mode setter `0x8005E460`, the
//!   event-flag accessors `0x80056CF0` / `0x80056C70`, the scene-position
//!   query `0x800D5790`, the effect-height helper `0x8006CED0`, the scene test
//!   `0x800CD2C0`, the sound call `0x80057F60`, the slip helpers
//!   `0x80047B70` / `0x80047EE0`, and the untranslated speed/pose helper
//!   `0x8004BC80`. It also reads the animation-rate tables at `0x802EE978`,
//!   `0x802EE9B4`, `0x802EE9F0`, `0x802EEA2C`, `0x802EEAC0`, `0x802EEAD8` and
//!   `0x802EEAE4`, and the effect-name tables at `0x80307D8C`, `0x80307F18`,
//!   `0x80308188`, `0x80308248` and `0x803082B4`. None of them touch this
//!   module's sequence-player table.
//! * The select-screen cluster calls main.dol helpers `0x8015F800`,
//!   `0x8015F9F0`, `0x802B9280`, `0x80195380`, `0x800C92F0` and `0x800C9610`,
//!   and reuses the already-translated [`crate::game::bases::character_change_select_base_update_remocon`],
//!   [`crate::game::bases::character_change_select_base_init_decided_character`] and
//!   [`crate::game::bases::character_change_select_base_init_option`]. The REL-local addresses are evidence
//!   addresses on the synthetic base, not runtime pointers.
//!
//! # Glossary (first use)
//!
//! * **DOL** - the Wii executable container `sys/main.dol`; addresses here are
//!   its *virtual* addresses (image base `0x80004000`), not file offsets.
//! * **BSS** - zero-initialised memory at `0x80351680..0x8042FC3C`; the player
//!   table at `0x803FC990` lives there.
//! * **NW4R / nw4hbm** - NintendoWare 4 Revolution, the SDK layer this sound
//!   code belongs to (see `docs/GLOSSARY.md`).
//! * **OSAlarm** - the SDK's 0x30-byte timer object (`OSCreateAlarm`,
//!   `OSSetAlarm`, `OSSetPeriodicAlarm`, `OSCancelAlarm`).
//! * **OS_BUS_CLOCK** - the `u32` time-base frequency at `0x800000F8`.
//! * **r13 / SDA** - the PowerPC small-data base; this cluster explicitly
//!   passes its bases, so no `unaff_r13` appears below.
//! * **Slot** - one of the four `0xA8`-byte records: `// inferred:` one sequence
//!   player each (the four players of the sound system).
//! * **Player actor** - the gameplay object that owns a world position at
//!   `+0xAC`, an animation controller at `+0x1EC`, an owning-player index at
//!   `+0x38D` and state flags at `+0x10D4`/`+0x10D8`. Distinct from the sound
//!   "sequence player".
//! * **Effect spawner** - `0x8008FB60` / `0x8008FBA0` / `0x8008FC80`, the
//!   shared binders that store a player index in an SDA global, call the effect
//!   system (`0x8016C890` or the indirect `+0xA0` slot), and restore the global
//!   to `-1`.
//! * **REL** - a relocatable module loaded beside `main.dol`; addresses in
//!   `d_basesNP` are reconstructed on the canonical synthetic base
//!   `0x80600000`. See `docs/REL.md`.
//! * **Character-change select** - the `d_basesNP` screen that lets each player
//!   choose a character. Its object holds a layout at `+0x90`, an interface at
//!   `+0x228`, four player-view pointers at `+0x80`, and the selected slot at
//!   `+0x2D8`.
//! * **Synthetic base** - the fixed address `0x80600000` assigned by
//!   `tools/rel2elf.mjs` for static analysis; not the runtime load address.
//!
//! # Status and provenance
//!
//! Promoted from `src/subsystems/r80260_802ed.rs` (thirteen sound functions)
//! and `src/subsystems/r80040_80080.rs` (eight gameplay actor functions). Wave 3
//! adds seventeen gameplay-actor functions from the `0x8004B290..0x8004D5A0`
//! run and seven select-screen functions from REL `d_basesNP`; their ledger rows
//! are in `ledger/agents/wave3-player.csv`. Wave 4 adds twenty-three
//! gameplay-actor functions from `0x8004BAC0..0x80057AD0`; their rows are in
//! `ledger/agents/wave4-player.csv`. Wave 5 adds twenty-three gameplay-actor
//! functions from `0x8004A2C0..0x8004F700`; their rows are in
//! `ledger/agents/wave5-player.csv`. Wave 39 adds thirty gameplay-actor
//! functions from `0x800534B0..0x8005D090`; their rows are in
//! `ledger/agents/wave39-player.csv`. The ledger module for all
//! ninety-one rows is `game/player`. Every row keeps its `# Original` evidence
//! block; this is a move, not a re-implementation.

use crate::game::layouts::{ActUnk80068de0FrameView, ActUnkCallActorPosFVtableView, ActUnkD282ChangeStateVtableView, ActUnkDBaseActorDraw2DActorOnLyt2VtableView, ActUnkE242CallEffect3fcVtableView, ActUnkReadF64DAddrView, ActUnkReadF64EAddrView, ActUnkW211aBindPartVtableView, ActUnkW91CallEffect3fcVtableView, ActUnkW92ReadF64AddrView};
use crate::game::layouts::{ActUnk8001d1d0Descriptor, ActUnk8001d1d0Record, ActUnk800464f0Levels, ActUnk800464f0Slot, ActUnk80058c10Slot, ActUnk80059030ActorPtr, ActUnk80059030Block, ActUnk80059030EntryPtr, ActUnk80059030FlagPtr, ActUnk80059030Flags, ActUnk80059030Index, ActUnk80059030MaskPtr, ActUnk80059030Record, ActUnk80059030Slot, ActUnk8006b330Slot, ActUnkDaPlBaseExecuteStateAnimePlayModel, ActUnkHash35Adaaa0B52B635EId, ActUnkHashE8F9A8B8172E2CfbBlock, ActUnkIntSLibCalcTimerIntCounter, ActUnkInvokePmfDPmf, ActUnkW109StateDescriptorBase, ActUnkW214dMemberTargetDDescriptor, ActUnkW282AcquireRankedSlot, ActUnkW282AcquireTaggedSlot, NMSndObject4Slot, PlUnk80044960Unk394};
use crate::game::layouts::{MVec3};
use crate::game::layouts::{PlUnk80042700, PlUnk80044960, PlUnk800618f0, PlUnk80062600, PlUnk80307930, PlUnk80323d38};
use crate::game::layouts::{PlUnk1a3, PlUnk1a4, PlUnk80045a10, PlUnk8005ccd0, PlUnk8006b330, PlUnk80429d38, PlUnk80429f10, PlUnk8042a488, PlUnk8042a4a8, PlUnk8042ae08, PlUnk8042ae28, PlUnkRecord3b0, PlUnkSnd9c};
use crate::game::layouts::{DBg, DBgParameter, DPyMdlBase, DPyMdlMng, DScStage, MVec2, NMSndObject, PlUnk8006b330Row};
pub(crate) use crate::game::bases::{
    interface_call, interface_call2, interface_call3, interface_call_desc, interface_call_f32_1,
    Descriptor,
};
pub(crate) use crate::platform::{self, call4, call5, call6, call7, call_u64};
pub(crate) use crate::game::layouts::{DActor, DBase, DBaseActor, DaPlBase, FBase, Vec3};

/// `fBase_c::MAIN_STATE_e::SUCCESS` (the CC0 Skyward Sword decomp's
/// `f_base.h`: `CANCELED`, `ERROR`, `SUCCESS`, `WAITING`).
pub(crate) const MAIN_STATE_SUCCESS: u32 = 2;

// ===========================================================================
// Absolute addresses and field offsets used by the player table.
//
// The shipped image has no symbol table; names below are either (a) plain
// addresses, or (b) `// inferred:` role names justified at the definition.
// ===========================================================================

/// Base of the four-slot player table in BSS.
///
/// `// inferred:` `0x80270AD0` lazily clears 4 records of `0xA8` bytes starting
/// at `0x803FC9C8` and stamps them with indices `0..=3`; `0x80270C20` walks the
/// same four records. `0x803FC990` is the table header, `0x803FC9C8` is
/// `header + 0x38`, which is exactly the bias in [`nw4r_snd_detail_remote_speaker_manager_get_remote_speaker`].
pub(crate) const PLAYER_TABLE: usize = 0x803F_C990;

/// Offset of the first slot from [`PLAYER_TABLE`] (`0x803FC9C8`).
pub(crate) const SLOT_FIRST: usize = 0x38;

/// Distance between two slot records (168 bytes).
pub(crate) const SLOT_STRIDE: usize = 0xA8;

/// Number of slots (`// observed:` all loops use 4).
pub(crate) const SLOT_COUNT: u32 = 4;

/// Slot byte `+0x00`: "object has been started" (set to 1 by start, 0 by stop).
pub(crate) const SLOT_STARTED: usize = 0x00;
/// Slot byte `+0x01`: "the update loop currently considers the slot busy".
pub(crate) const SLOT_RUNNING: usize = 0x01;
/// Slot byte `+0x02`: enables the parameter scan in [`nw4r_snd_remote_speaker_update_stream_data`].
pub(crate) const SLOT_SCAN_ENABLE: usize = 0x02;
/// Slot byte `+0x03`: one-shot flag consumed by [`nw4r_snd_remote_speaker_update_stream_data`].
pub(crate) const SLOT_PENDING: usize = 0x03;
/// Slot byte `+0x04`: "completion callback may fire".
pub(crate) const SLOT_CALLBACK_ENABLE: usize = 0x04;
/// Slot byte `+0x05`: "an async operation is in flight".
pub(crate) const SLOT_BUSY: usize = 0x05;
/// Slot byte `+0x06`: alarm A (at `+0x40`) is armed.
pub(crate) const SLOT_ALARM_A: usize = 0x06;
/// Slot byte `+0x07`: alarm B (at `+0x70`) is armed.
pub(crate) const SLOT_ALARM_B: usize = 0x07;
/// Slot word `+0x08`: state, `0` or an even number while idle, odd while queued.
pub(crate) const SLOT_STATE: usize = 0x08;
/// Slot word `+0x0C`: pending request, consumed by [`nw4r_snd_remote_speaker_update`].
pub(crate) const SLOT_REQUEST: usize = 0x0C;
/// Slot word `+0x10`: fallback request used when `+0x0C` is zero.
pub(crate) const SLOT_REQUEST_ALT: usize = 0x10;
/// Slot `0x20`-byte parameter block at `+0x14` (cleared by `memset` on success).
pub(crate) const SLOT_PARAMS: usize = 0x14;
/// Slot word `+0x34`: small index (`0..=3`) used as the async-op handle.
pub(crate) const SLOT_INDEX: usize = 0x34;
/// Slot word `+0x38`: completion callback, or 0.
pub(crate) const SLOT_COMPLETION: usize = 0x38;
/// Slot `OSAlarm` A at `+0x40` (`OSAlarm` is `0x30` bytes).
pub(crate) const SLOT_ALARM_A_OBJ: usize = 0x40;
/// Slot `OSAlarm` B at `+0x70`.
pub(crate) const SLOT_ALARM_B_OBJ: usize = 0x70;
/// Slot `u64` time-base snapshot at `+0xA0` (high word first).
pub(crate) const SLOT_TIME: usize = 0xA0;

/// `u32` bus-clock frequency at `0x800000F8` (OS global, `OS_BUS_CLOCK`).
pub(crate) const OS_BUS_CLOCK: usize = 0x8000_00F8;

// ---------------------------------------------------------------------------
// Callees outside this lane (called by absolute address).
// ---------------------------------------------------------------------------

/// `0x801B1140` - interrupt lock, returns the previous interrupt state.
///
/// `// inferred:` every caller saves the result and hands it back to
/// `0x801B1180`, which is the `OSDisableInterrupts`/`OSRestoreInterrupts`
/// contract.
pub(crate) const IRQ_DISABLE: usize = 0x801B_1140;
/// `0x801B1180` - interrupt restore (takes the token from [`IRQ_DISABLE`]).
pub(crate) const IRQ_RESTORE: usize = 0x801B_1180;
/// `0x801B5F80` - `OSGetTime`: returns a 64-bit time-base value.
pub(crate) const OS_GET_TIME: usize = 0x801B_5F80;

/// `0x801AB2E0` - `OSCreateAlarm`-shaped: zeroes the two words of an alarm.
///
/// `// observed:` the callee is literally `*p = 0; p[1] = 0`.
pub(crate) const ALARM_INIT: usize = 0x801A_B2E0;
/// `0x801ABA70` - store a user-data word at `alarm + 0x28`.
pub(crate) const ALARM_SET_USER: usize = 0x801A_BA70;
/// `0x801ABA80` - load the user-data word from `alarm + 0x28`.
pub(crate) const ALARM_GET_USER: usize = 0x801A_BA80;
/// `0x801AB640` - `OSCancelAlarm`-shaped: stops an alarm.
pub(crate) const ALARM_CANCEL: usize = 0x801A_B640;
/// `0x801AB540` - one-shot alarm setter. Arguments (as Ghidra shows them):
/// alarm, unused, delta-high, delta-low, handler.
pub(crate) const ALARM_SET: usize = 0x801A_B540;
/// `0x801AB5B0` - periodic alarm setter. Seven arguments, see [`nw4r_snd_detail_remote_speaker_manager_setup`].
pub(crate) const ALARM_SET_PERIODIC: usize = 0x801A_B5B0;

/// `0x801E1E20` - start an async operation: `(handle, mode, completion)`.
///
/// `// inferred:` the first argument comes back as the completion callback's
/// first parameter (see [`nw4r_snd_remote_speaker_speaker_on_callback`]), so it is an opaque operation handle.
pub(crate) const ASYNC_START: usize = 0x801E_1E20;
/// `0x801E35F0` - async-op query; `0` means "cannot submit" in [`nw4r_snd_remote_speaker_update_stream_data`].
pub(crate) const ASYNC_READY: usize = 0x801E_35F0;
/// `0x801E3680` - async-op submit: `(handle, params, len)`, non-zero = accepted.
pub(crate) const ASYNC_SUBMIT: usize = 0x801E_3680;

/// `0x800046B4` - `memset` wrapper: `(dst, value, len)`.
pub(crate) const MEMSET: usize = 0x8000_46B4;

/// `0x8027_B5F0` - global manager pointer used to reach the mutex at `+0x354`.
pub(crate) const MANAGER: usize = 0x8027_B5F0;
/// `0x801B2E60` / `0x801B2F40` - lock / unlock the manager's mutex at `+0x354`.
pub(crate) const MUTEX_LOCK: usize = 0x801B_2E60;
pub(crate) const MUTEX_UNLOCK: usize = 0x801B_2F40;
/// `0x80268C60` - global streaming handle used by the two cache operations.
pub(crate) const STREAM_HANDLE: usize = 0x8026_8C60;
/// `0x80268D90` / `0x80268EC0` - range store / range flush:
/// `(handle, address, length, 0)`. `// inferred:` from the identical argument
/// shape and their use on a just-written buffer.
pub(crate) const STREAM_STORE: usize = 0x8026_8D90;
pub(crate) const STREAM_FLUSH: usize = 0x8026_8EC0;
/// `0x8022_7EF0` - build the async parameter block used by [`nw4r_snd_remote_speaker_update_stream_data`].
pub(crate) const BUILD_PARAMS: usize = 0x8022_7EF0;
/// `0x80270AD0` - lazily initialise [`PLAYER_TABLE`] and return its address.
///
/// `// unknown:` not translated in this pass; its body is visible in
/// `80270ad0_FUN_80270ad0.c` (4 slots, indices 0..=3) and is the first item of
/// the next-target list.
pub(crate) const PLAYER_TABLE_GET: usize = 0x8027_0AD0;

// ===========================================================================
// Local call helper
//
// `crate::platform` provides every arity used here; only the result-preserving
// form of `call0` is missing, so it is defined once at the bottom.
// ===========================================================================

/// Calls a routine by absolute address with no arguments and keeps its result.
///
/// [`crate::platform::call0`] discards the return value; the player table, the
/// manager pointer and the interrupt lock all return a `u32` that matters.
///
/// # Safety
/// `addr` must be the entry point of a function taking no arguments.
pub(crate) unsafe fn call0_u32(addr: usize) -> u32 {
    // With guest memory, the guest function runs on the guest CPU; a host
    // call to a guest address would crash.
    #[cfg(feature = "guest-memory")]
    {
        platform::call_registers(addr, &[], &[]).expect("guest call (no arguments)").r3
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let f: extern "C" fn() -> u32 = core::mem::transmute(addr);
        f()
    }
}

// ===========================================================================
// Gameplay player actor: pose, animation predicates and effects,
// 0x80048C40..0x8004CD20.
//
// This is a second, unrelated use of the word "player". The cluster above is
// the sound library's sequence player; the functions below read the gameplay
// actor (world position at `+0xAC`, animation controller at `+0x1EC`, flags at
// `+0x10D4`/`+0x10D8`). They were promoted from
// `src/subsystems/r80040_80080.rs` with their docs and `# Original` evidence
// unchanged; only the shared field constants were renamed to `ACTOR_*` so they
// cannot be confused with the sequence-player `SLOT_*` offsets above.
// ===========================================================================

// ---------------------------------------------------------------------------
// Gameplay actor field offsets used by more than one function.
// ---------------------------------------------------------------------------

/// `float[3]` world position, handed to the effect spawner.
pub(crate) const ACTOR_POS: usize = 0x0AC;

/// Animation controller object passed to `0x80070720`/`0x80070820`/`0x80070760`.
pub(crate) const ACTOR_ANIM: usize = 0x1EC;

/// `u8` owning-player index (0..3); first argument of the effect spawner.
pub(crate) const ACTOR_OWNER: usize = 0x38D;

// ---------------------------------------------------------------------------
// Local helpers for the gameplay-actor cluster.
//
// `platform` exposes unsigned byte/word accessors and `call0..call7`; these
// three helpers add signed-byte and IEEE-754 single access. The target is
// big-endian, and `platform::read_u32` already reassembles the word, so the
// `f32` conversions are exact.
// ---------------------------------------------------------------------------

/// Read a signed 8-bit field.
///
/// The original uses `lbz` + `extsb` where the
/// value is then sign-extended (for example the player index).
#[inline]
pub(crate) unsafe fn read_i8(addr: usize) -> i8 {
    platform::read_u8(addr) as i8
}

/// Read an IEEE-754 single.
///
/// The target is big-endian; `platform::read_u32`
/// already reassembles the word, so `from_bits` is exact.
#[inline]
pub(crate) unsafe fn read_f32(addr: usize) -> f32 {
    f32::from_bits(platform::read_u32(addr))
}

/// Write an IEEE-754 single as its raw big-endian bits.
#[inline]
pub(crate) unsafe fn write_f32(addr: usize, value: f32) {
    platform::write_u32(addr, value.to_bits());
}

// ---------------------------------------------------------------------------
// 0x8004BF80 - copy one of three nine-float pose blocks
// ---------------------------------------------------------------------------

/// Copies nine floats from one of three pose blocks in the player's model
/// object into caller storage.
///
/// # Original
/// - Ghidra: `FUN_8004BF80` at `0x8004BF80` (336 bytes)
/// - Symbol: `hash_40536D1E_9E6F1C48`
/// - Evidence: `work/ghidra/main-gb/export/8004bf80_FUN_8004bf80.c`
///
/// # Arguments
/// - `player`: player object.
/// - `out`: pointer to nine writable `f32` slots (36 bytes).
///
/// # Returns
/// Nothing (`void`).
///
/// # Side effects
/// `0x80057650(player)` returns a model/transform object. Depending on
/// `da_pl_base_get_power_change_type(player, 0)`:
/// - state `0`: copy `+0x0C..+0x2C`;
/// - state `1`: copy `+0x30..+0x50`;
/// - state `2`: copy `+0x54..+0x74`.
/// Other states leave `out` untouched.
///
/// # Safety
/// `out` must point to nine writable floats. The model object must be live.
///
/// # Confidence
/// high - the three `lfs`/`stfs` blocks are fully unrolled and visible.
pub unsafe fn hash_40536_d1_e_9_e6_f1_c48(player: usize, out: usize) {
    // observed 0x8004BF94/0x8004BF98: second argument to 0x8004BF00 is 0.
    let state = da_pl_base_get_power_change_type(player, 0);

    // observed: `0x80057650` is called *inside* each matching branch
    // (0x8004BFC0, 0x8004C014, 0x8004C068), not once before the dispatch.
    let source = match state {
        0 => platform::call1(0x8005_7650, player as u32) as usize + 0x0C,
        1 => platform::call1(0x8005_7650, player as u32) as usize + 0x30,
        2 => platform::call1(0x8005_7650, player as u32) as usize + 0x54,
        _ => return,
    };

    // observed: nine consecutive `lfs`/`stfs` pairs, 4 bytes each.
    let mut i = 0;
    while i < 9 {
        write_f32(out + i * 4, read_f32(source + i * 4));
        i += 1;
    }
}

// ===========================================================================
// Gameplay player: remaining motion, animation-rate and effect helpers,
// 0x8004B290..0x8004D5A0.
//
// These are the siblings of the predicates above. They read the same actor
// fields (`+0x10C` speed, `+0x10D4`/`+0x10D8` flag words, `+0x1EC` animation
// controller, `+0xEA4` movement-state object) and either return a scale, clamp
// the speed field, or bind an effect through the shared spawners. None of them
// writes a renderer or sound state directly.
// ===========================================================================

// ---------------------------------------------------------------------------
// Table and constant addresses used by the motion/effect helpers.
// ---------------------------------------------------------------------------

/// `f32[16]` at `0x8042B840` (`r2 - 0x7840`), indexed by an animation state
/// byte. Entries 0 and 1 are `+1.0` and `-1.0`; the remaining entries are
/// documented but unused by this cluster. Verified against `main.elf`.
pub(crate) const ANIM_DIR_SCALE: usize = 0x8042_B840;

/// `4.0f` at `0x8042B8AC` (`r2 - 0x77D4`), the scale applied to the animation
/// direction table by [`da_pl_base_get_slip_max_speed_f`].
pub(crate) const ANIM_RATE_MULTIPLIER: f32 = 4.0;

/// `0.5f` at `0x8042B8C4` (`r2 - 0x77BC`), the half-speed multiplier used by
/// [`da_pl_base_set_sand_move_speed`]. This is the same constant as the threshold in
/// [`da_pl_base_check_saka_reverse`].
pub(crate) const SPEED_HALF: f32 = 0.5;

/// `10.0f` at `0x8042B8A4` (`r2 - 0x77DC`), added to the foot-water effect's
/// Y position after scaling by the table value.
pub(crate) const FOOT_WATER_Y: f32 = 10.0;

/// Nine `f32` scale values at `0x802EEACC`, indexed by the low byte returned by
/// the actor's `+0xE8` virtual slot. The table repeats `0.5, 0.8, 1.0`.
pub(crate) const FOOT_WATER_SCALE: usize = 0x802E_EACC;

/// Eight `int` values at `0x802EEAF0` (`0, 1, 2, ...`), indexed by the player
/// state word at `+0x1090`; [`da_pl_base_set_sound_ply_mode`] copies one into `+0xE9C`.
pub(crate) const PREVIEW_ID_TABLE: usize = 0x802E_EAF0;

/// Pointer table at `0x80308030`, indexed by `state * 2 + (stage != 3)`.
/// Each entry is the effect-name string passed to `0x8008FC80` by
/// [`da_pl_base_set_brake_smoke_effect`]. The first strings are `Wm_mr_brakesmoke_ss`.
pub(crate) const BRAKE_SMOKE_TABLE: usize = 0x8030_8030;

/// The player's movement-state object, embedded at `+0xEA4`. Its `+0x04` word
/// carries the bit flags tested by `0x8005E4D0`..`0x8005E520`.
pub(crate) const ACTOR_MOVE_STATE: usize = 0x0EA4;

// ---------------------------------------------------------------------------
// Local vtable call helpers.
//
// The gameplay actor keeps its class vtable pointer at `+0x60`; interface
// objects (for example the select screen's `+0x228`) keep their own vtable
// pointer as their first word. Both helpers make the two-step load explicit so
// the call sites below read like the C.
// ---------------------------------------------------------------------------

/// Calls `vtable[slot]` from the actor's class vtable at `player + 0x60`,
/// passing `player` as the first argument.
///
/// # Safety
/// `player + 0x60` must hold a valid vtable pointer and `slot` must name a
/// function entry in it.
pub(crate) unsafe fn call_actor_slot(player: usize, slot: usize, arg: u32) -> u32 {
    let vtable = platform::read_u32(player + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
    let method = platform::read_u32(vtable + slot) as usize;
    platform::call2(method, player as u32, arg)
}

/// Calls `vtable[slot]` from an interface object whose first word is the
/// vtable pointer, passing the object address as the first argument.
///
/// # Safety
/// `object` must point to a live interface object with `slot` in its vtable.
pub(crate) unsafe fn call_interface_slot(object: usize, slot: usize, arg: u32) -> u32 {
    let vtable = platform::read_u32(object) as usize;
    let method = platform::read_u32(vtable + slot) as usize;
    platform::call2(method, object as u32, arg)
}

// ===========================================================================
// Wave 4: motion, landing and effect siblings, 0x8004BAC0..0x8004D510,
// and the shared actor field accessors at 0x80056C70..0x80057AD0.
//
// This block continues the gameplay-actor work of wave 3. The 0x8004B.../C...
// functions are the speed and animation-rate dispatchers that sit between the
// predicates already translated above; the 0x8004C.../D... functions turn the
// resulting state into landing, slip, sand and turn effects. The 0x80056...
// functions are the small leaves those paths share: an event-flag bit array at
// `+0x1014`, the model-variant getter at vtable `+0x3D4`, and three slip/skid
// predicates. Every callee outside this file is still called by absolute
// address.
//
// Field names used below:
// * `+0x10C` horizontal speed (`ACTOR_SPEED`);
// * `+0x110` target/vertical speed (`ACTOR_SPEED_TARGET`);
// * `+0x11C` animation rate (`ACTOR_ANIM_RATE`);
// * `+0x111C` player state index (`ACTOR_STATE`);
// * `+0x1090` stage/terrain index (`ACTOR_STAGE`);
// * `+0x10D4` / `+0x10D8` flag words (`ACTOR_FLAGS`, `ACTOR_FLAGS2`);
// * `+0x1014` event-flag bit array (`ACTOR_EVENT_FLAGS`).
// ===========================================================================

// ---------------------------------------------------------------------------
// Wave-4 field offsets and tables.
// ---------------------------------------------------------------------------

/// Class vtable pointer, loaded and indexed by the `call_actor_slot*` helpers.
pub(crate) const ACTOR_CLASS_VTABLE: usize = 0x060;

/// `f32` horizontal speed.
pub(crate) const ACTOR_SPEED: usize = 0x10C;

/// `f32` target speed / vertical speed.
pub(crate) const ACTOR_SPEED_TARGET: usize = 0x110;

/// `f32` animation rate.
pub(crate) const ACTOR_ANIM_RATE: usize = 0x11C;

/// `i32` player state index.
pub(crate) const ACTOR_STATE: usize = 0x111C;

/// `i32` stage/terrain index (`3` is water in several branches).
pub(crate) const ACTOR_STAGE: usize = 0x1090;

/// First `u32` flag word.
pub(crate) const ACTOR_FLAGS: usize = 0x10D4;

/// Second `u32` flag word.
pub(crate) const ACTOR_FLAGS2: usize = 0x10D8;

/// Base of the event-flag bit array; bit `n` lives in word `n / 32`.
pub(crate) const ACTOR_EVENT_FLAGS: usize = 0x1014;

/// Actor sub-object pointer used for scene/terrain queries.
pub(crate) const ACTOR_SUB: usize = 0x0DE8;

/// `f32[3]` rate table at `0x802EEAC0` (`1.1, 0.9, 1.0`), indexed by the
/// animation-controller column returned by `0x80070820`. Verified in
/// `main.elf`.
pub(crate) const ANIM_RATE_TABLE_B: usize = 0x802E_EAC0;

/// `f32[3]` rate table at `0x802EEAD8` (`0.5, 0.8, 1.0`), indexed by the
/// low byte of the actor's `+0xE8` virtual slot.
pub(crate) const ANIM_RATE_TABLE_C: usize = 0x802E_EAD8;

/// `f32[3]` rate table at `0x802EEAE4` (`0.5, 0.8, 1.0`). Same use as
/// [`ANIM_RATE_TABLE_C`] but in the quicksand path.
pub(crate) const ANIM_RATE_TABLE_D: usize = 0x802E_EAE4;

/// Six 16-byte pose blocks at `0x802F55B8`, selected by the pose state and the
/// model variant. Each block is four `f32` values copied to the caller.
pub(crate) const POSE_BLOCK_TABLE: usize = 0x802F_55B8;

/// `0.05f` at `0x8042B904` (`r2 - 0x777C`), written to `+0x11C` when event
/// flag `0x31` is clear in [`da_pl_base_slip_power_set`].
pub(crate) const ANIM_RATE_SLOW: f32 = 0.05;

/// `0.09f` at `0x8042B908` (`r2 - 0x7778`), written when flag `0x31` is set.
pub(crate) const ANIM_RATE_FAST: f32 = 0.09;

/// `3.0f` at `0x8042B8A0` (`r2 - 0x77E0`), the multiplier applied while event
/// flag `0x89` is set.
pub(crate) const ANIM_RATE_BOOST: f32 = 3.0;

/// `0.375f` at `0x8042B914` (`r2 - 0x776C`), a damping factor in
/// [`da_pl_base_ice_power_change`].
pub(crate) const ANIM_RATE_DAMP: f32 = 0.375;

/// `0.25f` at `0x8042B918` (`r2 - 0x7768`), the low-speed damping factor.
pub(crate) const ANIM_RATE_DAMP_LOW: f32 = 0.25;

/// `0.004f` at `0x8042B910` (`r2 - 0x7770`), the near-stop rate.
pub(crate) const ANIM_RATE_STOP: f32 = f32::from_bits(0x3B83_126F);

/// `1.3f` at `0x8042BA10` (`r2 - 0x7670`), the minimum speed for the slip
/// predicate in [`da_pl_base_set_delay_help_jump`].
pub(crate) const SLIP_MIN_SPEED: f32 = f32::from_bits(0x3FA6_6666);

/// `0.1f` at `0x8042B8D0` (`r2 - 0x77B0`), the lower knee of the speed ramp in
/// [`hash_7_cc1596_c_3_a264_c7_d`].
pub(crate) const SPEED_RAMP_KNEE: f32 = f32::from_bits(0x3DCC_CCCD);

/// `0.9f` at `0x8042B91C` (`r2 - 0x7764`), the ramp span.
pub(crate) const SPEED_RAMP_SPAN: f32 = f32::from_bits(0x3F66_6666);

/// `1.11111f` at `0x8042B920` (`r2 - 0x7760`), the final ramp scale.
pub(crate) const SPEED_RAMP_SCALE: f32 = f32::from_bits(0x3F8E_38DA);

/// `3700.0f` at `0x8042B934` (`r2 - 0x774C`), used as the Z position when the
/// actor's `+0x1035` byte is `1` in [`da_pl_base_set_land_smoke_effect_light`].
pub(crate) const LAND_SMOKE_Z: f32 = 3700.0;

/// `0.6f` at `0x8042B92C` (`r2 - 0x7754`), a landing smoke scale.
pub(crate) const LAND_SMOKE_SCALE_WATER: f32 = f32::from_bits(0x3F19_999A);

/// `0.8f` at `0x8042B930` (`r2 - 0x7750`), a landing smoke scale.
pub(crate) const LAND_SMOKE_SCALE_GROUND: f32 = f32::from_bits(0x3F4C_CCCD);

/// Pointer table at `0x80307F18`, indexed by `state * 2 + (stage != 3)`;
/// entries are `Wm_mr_slipsmoke*` names.
pub(crate) const SLIP_SMOKE_TABLE: usize = 0x8030_7F18;

/// Pointer table at `0x80308188`, indexed by `state * 2 + terrain byte`; the
/// entries name `Wm_mr_turn_*` effects.
pub(crate) const TURN_EFFECT_TABLE: usize = 0x8030_8188;

/// Byte sound-id table in BSS at `0x803546F8`, lazily filled by
/// [`da_pl_base_set_turn_smoke_effect`] and indexed by the player state.
pub(crate) const TURN_SOUND_TABLE: usize = 0x8035_46F8;

/// BSS byte that records whether [`TURN_SOUND_TABLE`] was filled.
/// `r13 - 0x59F6` with `r13 = 0x8042F680`.
pub(crate) const TURN_SOUND_TABLE_READY: usize = 0x8042_9C8A;

/// Pointer table at `0x80307D8C`, indexed by `state * 3 + variant`; entries are
/// `Wm_mr_landsmoke*` / `Wm_mr_watersplash` names.
pub(crate) const LAND_SMOKE_TABLE: usize = 0x8030_7D8C;

/// Pointer table at `0x80308248`, indexed by the player state; entries name the
/// `Wm_mr_foot_*` effects.
pub(crate) const FOOT_EFFECT_TABLE: usize = 0x8030_8248;

/// Pointer table at `0x803082B4`: `Wm_mr_sanddive`, `..._m`, `..._s`.
pub(crate) const SAND_DIVE_TABLE: usize = 0x8030_82B4;

/// `f32` table in BSS at `0x80370DA8`; indexed by a terrain byte from the
/// actor sub-object. The original reads it without a bounds check.
pub(crate) const TERRAIN_SCALE_TABLE: usize = 0x8037_0DA8;

/// Descriptor word at `0x803089B0`, passed as the first word of the small
/// parameter block used by the actor's `+0x294` virtual slot.
pub(crate) const ACTOR_DESC_803089B0: u32 = 0x8030_89B0;

/// Global object at `0x8035429C`, passed as the second argument of the actor's
/// `+0x294` virtual slot. It lives in BSS and is populated at runtime.
pub(crate) const ACTOR_SLOT_8035429C: u32 = 0x8035_429C;

// ---------------------------------------------------------------------------
// Wave-5 field offsets, BSS tables and constants.
//
// `r2 = 0x80433080` and `r13 = 0x8042F680`; every `r2 - k` / `r13 - k`
// below was resolved with those bases and then read from `main.elf` or from
// the BSS segment map.
// ---------------------------------------------------------------------------

/// `f32` table at `0x802F5580`: seven animation rates for variant `0` followed
/// by seven for the non-zero model variant. Used by [`da_pl_base_air_power_set`].
pub(crate) const ALT_ANIM_RATE_TABLE: usize = 0x802F_5580;

/// BSS `u32[13]` at `0x803546C4`, lazily filled by [`da_pl_base_set_slip_se`] with sound
/// ids indexed by the player state.
pub(crate) const STATE_SOUND_TABLE: usize = 0x8035_46C4;

/// BSS byte at `0x80429C89` (`r13 - 0x59F7`): [`STATE_SOUND_TABLE`] is ready.
pub(crate) const STATE_SOUND_READY: usize = 0x8042_9C89;

/// BSS `u32[13]` at `0x8035472C`, lazily filled by [`da_pl_base_set_foot_sound`] with effect
/// ids indexed by the player state.
pub(crate) const STATE_EFFECT_TABLE: usize = 0x8035_472C;

/// BSS byte at `0x80429C8B` (`r13 - 0x59F5`): [`STATE_EFFECT_TABLE`] is ready.
pub(crate) const STATE_EFFECT_READY: usize = 0x8042_9C8B;

/// Global `i32` at `0x8042A204` (`r13 - 0x547C`). Value `2` suppresses the
/// state-effect call in [`da_pl_base_set_foot_sound`] (likely the pause/menu mode; the name
/// is inferred).
pub(crate) const GLOBAL_MODE_8042A204: usize = 0x8042_A204;

/// Global object at `0x8042A008` (`r13 - 0x5678`), the owner table passed to
/// `0x800D8BB0` by [`da_pl_base_initialize_state_funsui`].
pub(crate) const OWNER_TABLE_8042A008: usize = 0x8042_A008;

/// Global object at `0x80429D50` (`r13 - 0x5930`), the first argument of the
/// ground probe `0x80069270` in [`da_pl_base_demo_anm_boss_attention`].
pub(crate) const GROUND_PROBE_80429D50: usize = 0x8042_9D50;

/// Interface name `&DAT_8035455C`, queried by [`da_pl_base_update_funsui_pos`].
pub(crate) const IFACE_NAME_8035455C: u32 = 0x8035_455C;

/// Interface name `&DAT_8035431C`, used when the linked actor is absent in
/// [`da_pl_base_update_cloud_move`].
pub(crate) const IFACE_NAME_8035431C: u32 = 0x8035_431C;

/// First `f32` of the effect position pair at `0x80370E20` (BSS, runtime).
pub(crate) const EFFECT_POS_A_80370E20: usize = 0x8037_0E20;

/// Second `f32` of the effect position pair at `0x80370E24` (BSS, runtime).
pub(crate) const EFFECT_POS_B_80370E24: usize = 0x8037_0E24;

/// `f32` pair at `0x80371444` / `0x80371448`, passed to the interface effect in
/// [`da_pl_base_initialize_state_funsui`].
pub(crate) const EFFECT_A_80371444: usize = 0x8037_1444;

/// See [`EFFECT_A_80371444`].
pub(crate) const EFFECT_B_80371448: usize = 0x8037_1448;

/// `f32` pair at `0x803714B0` / `0x803714B4`, passed to the interface effect in
/// [`da_pl_base_demo_anm_boss_set_up`].
pub(crate) const EFFECT_C_803714B0: usize = 0x8037_14B0;

/// See [`EFFECT_C_803714B0`].
pub(crate) const EFFECT_D_803714B4: usize = 0x8037_14B4;

/// `f32` pair at `0x80371498` / `0x8037149C`, used when the ground probe fails
/// in [`da_pl_base_demo_anm_boss_attention`].
pub(crate) const EFFECT_E_80371498: usize = 0x8037_1498;

/// See [`EFFECT_E_80371498`].
pub(crate) const EFFECT_F_8037149C: usize = 0x8037_149C;

/// `f32` pair at `0x8037148C` / `0x80371490`, used when the ground probe hits
/// in [`da_pl_base_demo_anm_boss_attention`].
pub(crate) const EFFECT_G_8037148C: usize = 0x8037_148C;

/// See [`EFFECT_G_8037148C`].
pub(crate) const EFFECT_H_80371490: usize = 0x8037_1490;

/// `0.7f` at `0x8042B8F4` (`r2 - 0x778C`), the speed factor in
/// [`da_pl_base_initialize_state_funsui`].
pub(crate) const SPEED_FACTOR_07: f32 = 0.7;

/// `0.75f` at `0x8042B90C` (`r2 - 0x7774`), the animation rate written when
/// the speed exceeds the model's maximum in [`da_pl_base_normal_power_set`].
pub(crate) const ANIM_RATE_075: f32 = 0.75;

/// `0.45f` at `0x8042B924` (`r2 - 0x775C`), the short knockback limit.
pub(crate) const KNOCKBACK_LIMIT_SHORT: f32 = 0.45;

/// `0.55f` at `0x8042B928` (`r2 - 0x7758`), the long knockback limit.
pub(crate) const KNOCKBACK_LIMIT_LONG: f32 = 0.55;

/// `-1800.0f` at `0x8042B954` (`r2 - 0x772C`), passed to the actor's
/// `+0x428` slot by [`da_pl_base_init_demo_out_dokan`].
pub(crate) const STOP_IMPULSE_Y: f32 = -1800.0;

// ---------------------------------------------------------------------------
// Wave-4 vtable helpers.
// ---------------------------------------------------------------------------

/// Calls `vtable[slot]` from the actor vtable with `player` as the only
/// argument and returns its result.
///
/// # Safety
/// `player + 0x60` must hold a valid vtable pointer and `slot` must name a
/// one-argument method.
pub(crate) unsafe fn call_actor_slot1(player: usize, slot: usize) -> u32 {
    let vtable = platform::read_u32(player + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
    let method = platform::read_u32(vtable + slot) as usize;
    platform::call1(method, player as u32)
}

/// Calls `vtable[slot]` from the actor vtable with three arguments
/// (`player`, `arg1`, `arg2`).
///
/// # Safety
/// `player + 0x60` must hold a valid vtable pointer and `slot` must name a
/// three-argument method.
pub(crate) unsafe fn call_actor_slot3(player: usize, slot: usize, arg1: u32, arg2: u32) -> u32 {
    let vtable = platform::read_u32(player + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
    let method = platform::read_u32(vtable + slot) as usize;
    platform::call3(method, player as u32, arg1, arg2)
}

/// Address of the event-flag word that holds `flag`.
///
/// The original computes `(flag >> 5) + (flag < 0 && flag & 31 != 0)` and adds
/// it as a word index to `+0x1014`; that is C's round-toward-zero division by
/// 32 for negative values. All call sites use non-negative flag ids, but the
/// helper keeps the signed form.
///
/// # Safety
/// `flag` is only arithmetic; the caller must ensure the resulting word is
/// inside the actor object.
pub(crate) unsafe fn event_flag_word(player: usize, flag: u32) -> usize {
    let signed = flag as i32;
    let mut word = signed >> 5;
    if signed < 0 && (flag & 0x1F) != 0 {
        word += 1;
    }
    player + ACTOR_EVENT_FLAGS + (word as usize) * 4
}

/// Calls `vtable[slot]` on the actor with one `f32` argument in `f1`.
///
/// # Safety
/// `player + 0x60` must hold a valid vtable pointer and `slot` must name a
/// method whose second argument is `f32`.
pub(crate) unsafe fn call_actor_slot_f32(player: usize, slot: usize, value: f32) {
    let vtable = platform::read_u32(player + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
    let method = platform::read_u32(vtable + slot) as usize;
    let function = crate::platform::guest_fn!(method, fn(u32, f32) -> u32);
    let _ = function(player as u32, value);
}

/// Calls `vtable[slot]` on the actor and returns an `f32` result.
///
/// # Safety
/// `player + 0x60` must hold a valid vtable pointer and `slot` must name a
/// method that returns `f32` in `f1`.
pub(crate) unsafe fn call_actor_slot_f32_ret(player: usize, slot: usize) -> f32 {
    let vtable = platform::read_u32(player + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
    let method = platform::read_u32(vtable + slot) as usize;
    let function = crate::platform::guest_fn!(method, fn(u32) -> f32);
    function(player as u32)
}

/// Calls `vtable[slot]` on an interface object with `(f32, f32, f32, object,
/// u32)` and returns the integer result.
///
/// The three floats occupy `f1..f3`; the object and the id occupy `r3`/`r4`.
/// This is the shape of the `+0x5C` methods called by the effect helpers.
///
/// # Safety
/// `object` must start with a vtable pointer and `slot` must name this exact
/// five-argument method.
pub(crate) unsafe fn call_interface_slot_f32x3(
    object: usize,
    slot: usize,
    a: f32,
    b: f32,
    c: f32,
    id: u32,
) -> u32 {
    let vtable = platform::read_u32(object) as usize;
    let method = platform::read_u32(vtable + slot) as usize;
    let function = crate::platform::guest_fn!(method, fn(f32, f32, f32, u32, u32) -> u32);
    function(a, b, c, object as u32, id)
}

/// Calls `0x8015F470`, a "move a float toward a target" helper with signature
/// `(float *value, f32 target, f32 step)`.
///
/// # Safety
/// `value` must point to a writable `f32`, and `step` must be meaningful to
/// the original helper (zero means "no limit" in its other callers).
pub(crate) unsafe fn call_move_f32(value: usize, target: f32, step: f32) {
    let function = crate::platform::guest_fn!(0x8015_F470usize, fn(u32, f32, f32) -> u32);
    let _ = function(value as u32, target, step);
}

// ---------------------------------------------------------------------------
// 0x8004C0D0 - copy the pose block selected by the model variant
// ---------------------------------------------------------------------------

/// Copies one of six four-float pose blocks into caller storage.
///
/// The model variant comes from the actor's vtable `+0x3D4`; a non-zero value
/// adds `0x10` to the block address. The pose state from [`da_pl_base_get_power_change_type`] then
/// selects the block base (`+0x00`, `+0x20`, `+0x40`). States other than
/// `0`, `1` and `2` copy nothing.
///
/// # Original
/// - Ghidra: `FUN_8004C0D0` at `0x8004C0D0` (264 bytes)
/// - Symbol: `hash_3A727B0E_E5009CD8`
/// - Evidence: `work/ghidra/main-gb/export/8004c0d0_FUN_8004c0d0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `out`: pointer to at least four `u32` (or `f32`) words that receive the
///   block.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 16 bytes to `out`; calls the actor vtable `+0x3D4` and
/// [`da_pl_base_get_power_change_type`].
///
/// # Safety
/// `out` must be writable for 16 bytes and `player + 0x60` must hold a live
/// vtable.
///
/// # Confidence
/// high - the table offsets (`0x802F55B8`, `0x802F55D8`, `0x802F55F8`) and the
/// 16-byte copies were verified in `main.elf`.
pub unsafe fn hash_3_a727_b0_e_e5009_cd8(player: usize, out: usize) {
    // observed 0x8004C108: `(-u | u) >> 31` produces 1 when the virtual result
    // is non-zero; multiplying by -0x10 turns it into +16 or 0.
    let variant = call_actor_slot1(player, 0x3D4);
    let offset = if variant != 0 { 0x10 } else { 0 };

    let pose = da_pl_base_get_power_change_type(player, 0);
    let base = match pose {
        0 => POSE_BLOCK_TABLE + offset,
        1 => POSE_BLOCK_TABLE + 0x20 + offset,
        2 => POSE_BLOCK_TABLE + 0x40 + offset,
        _ => return,
    };
    for i in 0..4 {
        platform::write_u32(out + i * 4, platform::read_u32(base + i * 4));
    }
}

// ---------------------------------------------------------------------------
// 0x8004C700 - speed-ramp transfer curve
// ---------------------------------------------------------------------------

/// Maps a signed speed ratio through the two-segment ramp used for turning.
///
/// The value is made positive, the portion below `0.1` is discarded, the
/// remaining `0.1..1.0` range is rescaled to `0..0.9`, and the result is
/// multiplied by `1.11111`. The original sign is restored at the end.
///
/// # Original
/// - Ghidra: `FUN_8004C700` at `0x8004C700` (116 bytes)
/// - Symbol: `hash_7CC1596C_3A264C7D`
/// - Evidence: `work/ghidra/main-gb/export/8004c700_FUN_8004c700.c`
///
/// # Arguments
/// - `value`: signed speed ratio.
///
/// # Returns
/// The ramped value, with the sign of `value`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the function only performs floating-point arithmetic.
///
/// # Confidence
/// high - all four constants (`0.1`, `0.9`, `1.0`, `1.11111`) and the two
/// `fcmpo` branches were verified in `main.elf`.
pub unsafe fn hash_7_cc1596_c_3_a264_c7_d(value: f32) -> f32 {
    let negative = value < 0.0;
    let magnitude = if negative { -value } else { value };

    let mut ramped = if SPEED_RAMP_KNEE <= magnitude {
        (magnitude - SPEED_RAMP_KNEE) / SPEED_RAMP_SPAN
    } else {
        0.0
    };
    ramped = if SPEED_RAMP_KNEE <= ramped {
        (ramped - SPEED_RAMP_KNEE) / SPEED_RAMP_SPAN
    } else {
        0.0
    };
    if negative {
        ramped = -ramped;
    }
    ramped * SPEED_RAMP_SCALE
}

/// Records the active turn-effect state and the "interface active" byte.
///
/// # Safety
/// `player` must point to the live player object.
pub(crate) unsafe fn record_turn_state(player: usize) {
    DaPlBase::at(player as usize).set_unk_5a8((DaPlBase::at(player).state()) as i32);
    DaPlBase::at(player as usize).set_unk_5ac(1);
}

// ---------------------------------------------------------------------------
// 0x800579C0 - shared slip/skid starter
// ---------------------------------------------------------------------------

/// Starts the slip/skid path when the actor is on a compatible surface.
///
/// Returns `0` early when flag `0x4000` is set, event flag `0x87` is set, or
/// flags `0x00000002` + `0x08000000` say the actor is already committed. When
/// the actor sub-object's `+0x160` bit 0 is set and `0x80047EE0` accepts, the
/// result of `0x80047B70` is returned. Otherwise the movement query
/// `0x8005E6F0` must succeed; the function then calls the actor's `+0x294`
/// virtual slot with a four-word descriptor block and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_800579C0` at `0x800579C0` (268 bytes)
/// - Symbol: `hash_6EE3E681_5CE4AE53`
/// - Evidence: `work/ghidra/main-gb/export/800579c0_FUN_800579c0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `param_2`: stored in the descriptor block at `+0x0C`.
/// - `param_3`: stored in the descriptor block at `+0x08`.
///
/// # Returns
/// `1` when the virtual path ran, the result of `0x80047B70` in the special
/// case, or `0` when rejected.
///
/// # Side effects
/// May call `0x80047EE0`, `0x80047B70` and the actor's `+0x294` slot; writes a
/// 16-byte stack block.
///
/// # Safety
/// `player + 0xDE8 -> +0x04` must be readable and `player + 0x60` must hold a
/// live vtable.
///
/// # Confidence
/// medium - the gates, descriptor contents and call shape are observed; the
/// effect started by slot `+0x294` is not named.
pub unsafe fn hash_6_ee3_e681_5_ce4_ae53(player: usize, param_2: u32, param_3: u32) -> u32 {
    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x4000) != 0
        || platform::call2(0x8005_6CF0, player as u32, 0x87) != 0
    {
        return 0;
    }
    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 2) != 0
        && (crate::game::layouts::DaPlBase::at(player as usize).flags_10d8() & 0x0800_0000) == 0
    {
        return 0;
    }

    let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
    let actor_object = DPyMdlMng::at(sub).model() as usize;
    if (DPyMdlBase::at(actor_object).unk_160() & 1) != 0
        && platform::call1(0x8004_7EE0, player as u32) != 0
    {
        return platform::call1(0x8004_7B70, player as u32);
    }

    if platform::call1(0x8005_E6F0, (player + ACTOR_MOVE_STATE) as u32) != 0 {
        // 0x80057A7C: the block is at r1+8 of this frame; slot +0x294
        // (changeState) keeps its address at +0x14A0, so it must be the
        // original's own stack slot.
        let mut descriptor = crate::platform::GuestLocal::at_frame(8, [0u32; 4]);
        descriptor[0] = ACTOR_DESC_803089B0;
        descriptor[1] = 0.0f32.to_bits();
        descriptor[2] = param_3;
        descriptor[3] = param_2;

        // observed 0x80057A94: the vtable slot +0x294 is called with
        // (player, 0x8035429C, &descriptor).
        let _ = call_actor_slot3(
            player,
            0x294,
            ACTOR_SLOT_8035429C,
            descriptor.as_mut_ptr() as u32,
        );
        return 1;
    }
    0
}

// ===========================================================================
// Character-change select lifecycle - REL `d_basesNP`, synthetic base
// 0x80600000.
//
// **Synthetic-base warning.** `0x80600000` is the canonical static-analysis
// base assigned by `tools/rel2elf.mjs`; the Wii REL loader chooses the real
// runtime address. Addresses below are therefore evidence addresses, not
// runtime pointers. Calls into `main.dol` (`0x800C....`, `0x8015....`,
// `0x8019....`, `0x802B....`) keep their normal absolute addresses.
//
// The select-screen object layout is documented in `src/game/bases.rs`: the
// interface used here is at `+0x228` (vtable pointer in its first word), the
// selected slot is `+0x2D8`, the preview index `+0x2D4`, and the player-view
// array is `+0x80`. Two lookups (`806027C0`, `806027E0`) were already
// translated in `game::bases` and are called through that module instead of
// being duplicated.
// ===========================================================================


// ---------------------------------------------------------------------------
// 0x80601CD0 - array-element delete helper
// ---------------------------------------------------------------------------

/// Frees an array element when the delete flag is positive.
///
/// This is the destructor callback installed by the select-screen constructor
/// (`0x802DC9A0(..., 0x80601CD0, 0xC, 4)` in `game::bases`). It performs no
/// cleanup of its own; only the `0x802B9280` free is conditional.
///
/// # Original
/// - Ghidra: `FUN_80601CD0` at `0x80601CD0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80601cd0_FUN_80601cd0.c`
/// - Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// - `object`: array element, or `0`.
/// - `delete_flag`: free only when greater than zero.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Conditionally calls `0x802B9280`.
///
/// # Safety
/// As [`destroy_arrow_state_object_80601be0`].
///
/// # Confidence
/// high - one branch and one call.
pub unsafe fn object_free_if_flag_80601cd0(object: usize, delete_flag: i32) -> usize {
    if object != 0 && delete_flag > 0 {
        platform::call1(0x802B_9280, object as u32);
    }
    object
}

// ---------------------------------------------------------------------------
// 0x80601EF0 - delete helper with a member at +0x18
// ---------------------------------------------------------------------------

/// Destroys an object that owns a second helper at `+0x18`.
///
/// The member is passed to `0x8015F9F0(member, 0)` (a no-op for a zero flag),
/// then the object itself is freed when `delete_flag > 0`. Note that the
/// original tests `object + 0x18 != 0`, which is always true for a non-null
/// object; it is kept to preserve the control flow.
///
/// # Original
/// - Ghidra: `FUN_80601EF0` at `0x80601EF0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80601ef0_FUN_80601ef0.c`
/// - Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// - `object`: object to tear down, or `0`.
/// - `delete_flag`: free only when greater than zero.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(object + 0x18, 0)` and conditionally `0x802B9280`.
///
/// # Safety
/// `object + 0x18` must be a live helper object when `object` is non-zero.
///
/// # Confidence
/// high - the member call and free are explicit.
pub unsafe fn object_destroy_member_and_free_80601ef0(object: usize, delete_flag: i32) -> usize {
    if object != 0 {
        if object + 0x18 != 0 {
            platform::call2(0x8015_F9F0, (object + 0x18) as u32, 0);
        }
        if delete_flag > 0 {
            platform::call1(0x802B_9280, object as u32);
        }
    }
    object
}


// ---------------------------------------------------------------------------
// 0x80052ed0 - decrement counter if non-zero
// ---------------------------------------------------------------------------

/// If *param points to non-zero, decrements it; returns new value.
///
/// # Original
/// - Ghidra: FUN_80052ED0 at 0x80052ED0 (28 bytes)
/// - Evidence: work/ghidra/main-gb/export/80052ed0_FUN_80052ed0.c
///
/// # Arguments
/// - counter: pointer to u32.
///
/// # Returns
/// *counter after possible decrement.
///
/// # Confidence
/// high.
///
/// Symbol: `int sLib::calcTimer<int>(int*)`
pub unsafe fn int_s_lib_calc_timer_int(counter: *mut u32) -> u32 {
    if ActUnkIntSLibCalcTimerIntCounter::at(counter as usize).unk_0() != 0 {
        ActUnkIntSLibCalcTimerIntCounter::at(counter as usize).set_unk_0(ActUnkIntSLibCalcTimerIntCounter::at(counter as usize).unk_0().wrapping_sub(1));
    }
    ActUnkIntSLibCalcTimerIntCounter::at(counter as usize).unk_0()
}


// ---------------------------------------------------------------------------
// 0x80052220 - is the live effect id the requested one
// ---------------------------------------------------------------------------

/// Reports whether the player's current effect id equals `value`.
///
/// Both gates must pass first: event flag `0x72` must be set and the mode byte
/// at `+0x3F4` must be `2`. The id itself is the `+0x154` word of the inner
/// object reached through `+0xDE8 -> +0x04`, the same pair used by
/// [`da_pl_base_hip_action_stand_normal`] and [`da_pl_base_hip_action_ready`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80052220`.
/// - Extent: `0x80052220..0x80052290` (112 bytes, 27 words), ending at the
///   `blr` at `0x8005228C`; the next body starts at `0x80052290`
///   ([`da_pl_base_set_anime_play_standard_type`]), which seeds the same `+0x3F4` byte.
/// - Reach: no `b`/`bl` in the main image; `d_basesNP` calls it from
///   `0x8065F168` and `0x806611CC`, `d_en_bossNP` from `0x80C2AD2C`. No data
///   word names it.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `stw r31,0xC(r1)`; `mr r31,r4`; `li r4,0x72`; `stw r30,0x8(r1)`;
///   `mr r30,r3`; `bl 0x80056CF0`; `cmpi cr0,0,r3,0`;
///   `4182002C bc 12,2` (`beq`, return `0`); `lbz r0,0x3F4(r30)`;
///   `cmpi cr0,0,r0,2`; `40820020 bc 4,2` (`bne`, return `0`);
///   `lwz r3,0xDE8(r30)`; `lwz r3,4(r3)`; `lwz r0,0x154(r3)`;
///   `cmp cr0,r31,r0`; `4082000C bc 4,2` (`bne`, return `0`); `li r3,1`;
///   `b` epilogue; tail `li r3,0`; epilogue; `blr`.
/// - Polarity re-checked: the compare is `cmp cr0,r31,r0` (X31 `XO = 0`), so
///   the equality test is the direct register pair, not a sign test.
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `value`: effect id to compare against `inner + 0x154`.
///
/// # Returns
/// `1` when flag `0x72` is set, the mode is `2` and the ids match; else `0`.
///
/// # Side effects
/// None; reads only.
///
/// # Safety
/// `player + 0xDE8` must point at the scene sub-object and its `+0x04` word at
/// a readable inner object.
///
/// # Confidence
/// high - the two gates, the pointer chain and the equality result are literal.
///
/// Symbol: `daPlBase_c::isControlDemoAnm(int)`
pub unsafe fn da_pl_base_is_control_demo_anm(player: usize, value: u32) -> u32 {
    if da_pl_base_is_status(player, 0x72) == 0 {
        return 0;
    }
    if crate::game::layouts::DaPlBase::at(player as usize).unk_3f4() != 2 {
        return 0;
    }
    let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
    let inner = DPyMdlMng::at(sub).model() as usize;
    u32::from(DPyMdlBase::at(inner).unk_154() == value)
}


// ---------------------------------------------------------------------------
// Animation-name literals used by the 0x72 player state.
// ---------------------------------------------------------------------------

/// Animation-name string at `0x8035425C` (Ghidra `&DAT_8035425c`).
pub(crate) const ANIM_NAME_8035425C: usize = 0x8035_425C;

/// Animation-name string at `0x8035461C` (Ghidra `&DAT_8035461c`).
pub(crate) const ANIM_NAME_8035461C: usize = 0x8035_461C;

// ===========================================================================
// Wave 14: player attack/power-up and character-swap handlers
//
// Two contiguous groups, both read from `work/dol/main.elf`:
//
// * `0x800480D0..0x80048E40` - the player's short attack/landing poses. Each
//   handler writes `+0x14A4` (attack pose id), starts a three-float effect
//   through the interface object at `[[player+0xDE8]+4]`, and sets event flags
//   `0x30`, `0x97` or `0xC4`.
// * `0x8004DE50..0x8004E980` - the "player changed / power-up applied" path.
//   It keeps one bit per character in the two SDA masks at `0x80429CD0` and
//   `0x80429CD8`, informs the manager at `0x80429C94`, and drives the small
//   interface object mounted at `player+0x1418`.
//
// `r2 = 0x80433080` and `r13 = 0x8042F680`; the floats in the `0x8042B8xx`
// block come from `main.elf`, the `0x80370Exx` vectors and the interface
// objects at `0x80354xxx` are BSS and are read at runtime.
// ===========================================================================

/// `0.0f` at `0x8042B878` (`r2 - 0x7808`), the actor's zero.
pub(crate) const ACTOR_ZERO: f32 = 0.0;

/// `1.0f` at `0x8042B874` (`r2 - 0x780C`), written to `+0xEC` by
/// [`da_pl_base_set_hip_attack_ready`].
pub(crate) const ACTOR_ONE: f32 = 1.0;

/// `16.0f` at `0x8042B87C` (`r2 - 0x7804`): the default cap and the added base
/// in [`da_pl_base_get_water_dokan_center_offset`].
pub(crate) const DROP_BASE_16: f32 = 16.0;

/// `-1800.0f` at `0x8042B954` (`r2 - 0x772C`), the `f1` argument of actor slot
/// `+0x428` in [`da_pl_base_init_demo_in_dokan`].
pub(crate) const RESET_RATE_MINUS_1800: f32 = -1800.0;

/// `2.5f` at `0x8042B8CC` (`r2 - 0x77B4`), the absolute-speed gate in
/// [`da_pl_base_check_turn`].
pub(crate) const SPEED_GATE_2_5: f32 = 2.5;

/// First `f32` of the effect vector at `0x80370E8C` (BSS, runtime-initialised).
pub(crate) const EFFECT_VEC_80370E8C: usize = 0x8037_0E8C;

/// Second `f32` of [`EFFECT_VEC_80370E8C`].
pub(crate) const EFFECT_VEC_80370E90: usize = 0x8037_0E90;

/// First `f32` of the effect vector at `0x80370ED4` (BSS, runtime-initialised).
pub(crate) const EFFECT_VEC_80370ED4: usize = 0x8037_0ED4;

/// Second `f32` of [`EFFECT_VEC_80370ED4`].
pub(crate) const EFFECT_VEC_80370ED8: usize = 0x8037_0ED8;

/// First `f32` of the effect vector at `0x80370EE0` (BSS, runtime-initialised).
pub(crate) const EFFECT_VEC_80370EE0: usize = 0x8037_0EE0;

/// Second `f32` of [`EFFECT_VEC_80370EE0`].
pub(crate) const EFFECT_VEC_80370EE4: usize = 0x8037_0EE4;

/// First `f32` of the effect vector at `0x80370EEC` (BSS, runtime-initialised).
pub(crate) const EFFECT_VEC_80370EEC: usize = 0x8037_0EEC;

/// Second `f32` of [`EFFECT_VEC_80370EEC`].
pub(crate) const EFFECT_VEC_80370EF0: usize = 0x8037_0EF0;

/// `f32` table at `0x802EEA68`, indexed by the byte returned from actor slot
/// `+0xE8`; entry 0 is `0.7`, entry 1 is `0.8`.
pub(crate) const DROP_SCALE_TABLE_802EEA68: usize = 0x802E_EA68;

/// `f32` table at `0x802EEB10`, indexed by the signed word at `player+0x14D4`;
/// values include `12`, `15`, `13`, `34`, `36`, `38`, `40`, `42`, `44`, `32`,
/// `20` and `0`.
pub(crate) const ANIM_LIMIT_TABLE_802EEB10: usize = 0x802E_EB10;

/// SDA word at `0x80429CD0` (`r13 - 0x59B0`): first of the two per-character
/// bit masks updated by [`da_pl_base_on_demo`] and [`da_pl_base_off_demo`].
pub(crate) const MASK_A_80429CD0: usize = 0x8042_9CD0;

/// SDA word at `0x80429CD8` (`r13 - 0x59A8`): second per-character bit mask.
pub(crate) const MASK_B_80429CD8: usize = 0x8042_9CD8;

/// SDA word at `0x80429CD4` (`r13 - 0x59AC`), set to `1` by
/// [`da_pl_base_change_next_scene`].
pub(crate) const FLAG_80429CD4: usize = 0x8042_9CD4;

/// SDA pointer at `0x80429C94` (`r13 - 0x59EC`): the game manager whose
/// `+0x70` and `+0x80` fields track the active character.
pub(crate) const MANAGER_80429C94: usize = 0x8042_9C94;

/// SDA pointer at `0x80429FC0` (`r13 - 0x56C0`): an object whose byte `+0x19`
/// is set when the active character changes.
pub(crate) const UI_80429FC0: usize = 0x8042_9FC0;

/// SDA byte at `0x80429CF8` (`r13 - 0x5988`): four low-bit flags written by
/// [`da_pl_base_stop_other`] and [`da_pl_base_play_other`].
pub(crate) const BYTE_FLAGS_80429CF8: usize = 0x8042_9CF8;

/// SDA pointer at `0x8042A070` (`r13 - 0x5610`): an object whose `+4` word is
/// shifted right by 12 in [`da_pl_base_check_time_out`].
pub(crate) const PAGE_OBJECT_8042A070: usize = 0x8042_A070;

/// SDA pointer at `0x8042A440` (`r13 - 0x5240`): object queried through slot
/// `+0x10` in [`da_pl_base_execute_state_demo_start_wait`].
pub(crate) const NOTICE_OBJECT_8042A440: usize = 0x8042_A440;

/// SDA pointer at `0x8042A1C8` (`r13 - 0x54B8`): the four-player array; entry
/// stride `0x3B0` and the current index at `+0x120E`.
pub(crate) const PLAYER_ARRAY_8042A1C8: usize = 0x8042_A1C8;

/// Interface object at `0x8035476C`, passed to [`da_pl_base_change_demo_state`] by the normal
/// (non-damage) path.
pub(crate) const IFACE_8035476C: usize = 0x8035_476C;

/// Interface object at `0x80354BEC`, passed to [`da_pl_base_change_demo_state`] by the damage
/// path.
pub(crate) const IFACE_80354BEC: usize = 0x8035_4BEC;

/// Animation/turn name at `0x8035441C`, used by the vtable slot `+0x294`.
pub(crate) const TURN_NAME_8035441C: usize = 0x8035_441C;

/// Calls `vtable[slot]` on an interface object with only the object in `r3`.
///
/// # Original
/// Host-side helper; no binary address. [`call_actor_slot1`] has the same shape
/// for the actor vtable at `player+0x60`.
///
/// # Safety
/// `object` must start with a valid vtable pointer and `slot` must name a
/// one-argument method.
///
/// # Confidence
/// high - mechanical wrapper.
pub(crate) unsafe fn call_interface_slot0(object: usize, slot: usize) -> u32 {
    let vtable = platform::read_u32(object) as usize;
    let method = platform::read_u32(vtable + slot) as usize;
    platform::call1(method, object as u32)
}

// ===========================================================================
// Wave 18: player motion, animation-result, and shared-accessor bodies
//
// Twenty-two fixed-address functions in `0x8004E040..0x80052500` that sit
// between the Wave 14 attack/pose cluster (`0x800480D0..0x8004E980`) and the
// movement helpers already translated in Wave 5.
//
// The group covers, in order:
//
// * shared leaf accessors (`0x8004E040`, `0x80051420`),
// * the animation-result and ground/bonus dispatch chain
//   (`0x8004F300`, `0x8004F480`, `0x8004F740`, `0x800504B0`, `0x80050A00`),
// * the airborne-ground and carry/throw helpers
//   (`0x80050E60`, `0x80051240`, `0x80051490`, `0x80051930`),
// * the small state toggles (`0x80051080..0x800511A0`),
// * the `0x72` event-flag handlers (`0x80051E70..0x80052420`), and
// * the swept landing query `0x80052500` that `0x800526C0` wraps.
//
// All addresses are DOL virtual addresses. `r2 = 0x80433080` and
// `r13 = 0x8042F680`. The `0x80370Dxx` and `0x803711xx` vectors and the
// `0x8035xxxx` interface objects are BSS and are read at runtime. The
// `0x8042B9xx` floats are constants in `work/dol/main.elf`.
//
// The functions are grouped by data flow rather than address order so that a
// reader can follow one path at a time; each body keeps the original
// `fn_<address>` name from the Ghidra export.
// ===========================================================================

// ---------------------------------------------------------------------------
// Shared SDA pointers and tables
// ---------------------------------------------------------------------------

/// Stage/area record table at `0x80429E98` (`r13 - 0x57E8`). Each record is
/// `0x3B0` bytes; a zero word at `+0x2C` means "no record".
pub(crate) const W18_STAGE_TABLE_80429E98: usize = 0x8042_9E98;

/// SDA word at `0x80429CA0` (`r13 - 0x59E0`); compared with `1` before
/// [`da_pl_base_stop_other`] runs.
pub(crate) const W18_MODE_80429CA0: usize = 0x8042_9CA0;

/// SDA bit field at `0x80429F80` (`r13 - 0x5700`); bit 1 is the
/// "co-op/character-hold active" predicate used by [`da_pl_base_is_player_game_stop`].
pub(crate) const W18_FLAGS_80429F80: usize = 0x8042_9F80;

/// SDA pointer at `0x80429FC0` (`r13 - 0x56C0`), the stage/resource manager
/// passed to `0x800CFDE0`/`0x800CFCA0`.
pub(crate) const W18_RESOURCE_80429FC0: usize = 0x8042_9FC0;

/// SDA pointer at `0x80429FB0` (`r13 - 0x56D0`), the sound/event manager
/// passed to `0x800CE8C0`/`0x800CEA70`.
pub(crate) const W18_SOUND_80429FB0: usize = 0x8042_9FB0;

/// SDA pointer at `0x8042A488` (`r13 - 0x51F8`), the UI/event dispatcher.
pub(crate) const W18_UI_8042A488: usize = 0x8042_A488;

/// SDA pointer at `0x8042A050` (`r13 - 0x5630`), the actor-spawn manager.
pub(crate) const W18_ACTOR_MANAGER_8042A050: usize = 0x8042_A050;

/// Pointer table at `0x80308450`, indexed by the selector argument of
/// [`da_pl_base_set_demo_out_dokan_action`]; entries are interface objects passed to [`da_pl_base_change_demo_state`].
pub(crate) const W18_IFACE_TABLE_80308450: usize = 0x8030_8450;

/// Interface object at `0x80354AAC`, used when the animation byte is `0x16`.
pub(crate) const W18_IFACE_80354AAC: usize = 0x8035_4AAC;

/// Interface objects at `0x8035482C`/`0x803548AC`/`0x803548EC`, chosen by the
/// animation byte in [`da_pl_base_set_exit_rail_dokan`].
pub(crate) const W18_IFACE_8035482C: usize = 0x8035_482C;
pub(crate) const W18_IFACE_803548AC: usize = 0x8035_48AC;
pub(crate) const W18_IFACE_803548EC: usize = 0x8035_48EC;

/// Animation-name string at `0x8035421C` used by the airborne helper.
pub(crate) const W18_ANIM_NAME_8035421C: usize = 0x8035_421C;

/// Interface object at `0x80354BAC` used by the carry/throw helper.
pub(crate) const W18_IFACE_80354BAC: usize = 0x8035_4BAC;

/// Per-stage table at `0x802EEB50`, indexed by `player + 0x434`.
pub(crate) const W18_STAGE_TABLE_802EEB50: usize = 0x802E_EB50;

/// First float of the per-index effect table at `0x80370DCC`; stride `0xC`.
pub(crate) const W18_EFFECT_TABLE_X_80370DCC: usize = 0x8037_0DCC;

/// Second float of the same effect table at `0x80370DD0`; stride `0xC`.
pub(crate) const W18_EFFECT_TABLE_Y_80370DD0: usize = 0x8037_0DD0;

/// Float at `0x803711C8`, the first component used by [`da_pl_base_init_demo_goal_base`].
pub(crate) const W18_EFFECT_X_803711C8: usize = 0x8037_11C8;

/// Float at `0x803711CC`, the second component used by [`da_pl_base_init_demo_goal_base`].
pub(crate) const W18_EFFECT_Y_803711CC: usize = 0x8037_11CC;

/// Float at `0x803711EC`, the first component used by [`da_pl_base_set_demo_goal_multi_jump`].
pub(crate) const W18_EFFECT_X_803711EC: usize = 0x8037_11EC;

/// Float at `0x803711F0`, the second component used by [`da_pl_base_set_demo_goal_multi_jump`].
pub(crate) const W18_EFFECT_Y_803711F0: usize = 0x8037_11F0;

/// Direction table at `0x8042B840` (`r2 - 0x7840`): entry `0` is `1.0`,
/// entry `1` is `-1.0`; [`da_pl_base_is_hit_ground_kinopio_walk`] indexes it with the raw direction word.
pub(crate) const W18_DIRECTION_TABLE_8042B840: usize = 0x8042_B840;

// ---------------------------------------------------------------------------
// Constants read from `work/dol/main.elf`
// ---------------------------------------------------------------------------

/// `0.0f` (also defined as [`ACTOR_ZERO`], repeated here so the Wave-18
/// bodies read without cross-references).
pub(crate) const W18_ZERO: f32 = 0.0;

/// `2.0f` at `0x8042B968` (`r2 - 0x7718`).
pub(crate) const W18_TWO: f32 = 2.0;

/// `-2.0f` at `0x8042B8D8` (`r2 - 0x77A8`).
pub(crate) const W18_NEG_TWO: f32 = -2.0;

/// `4.0f` at `0x8042B8AC` (`r2 - 0x77D4`).
pub(crate) const W18_FOUR: f32 = 4.0;

/// `-4.0f` at `0x8042B8E0` (`r2 - 0x77A0`), the fall-speed cap.
pub(crate) const W18_NEG_FOUR: f32 = -4.0;

/// `5.0f` at `0x8042B900` (`r2 - 0x7780`), the second effect component.
pub(crate) const W18_FIVE: f32 = 5.0;

/// `8.0f` at `0x8042B938` (`r2 - 0x7748`).
pub(crate) const W18_EIGHT: f32 = 8.0;

/// `10.0f` at `0x8042B8A4` (`r2 - 0x77DC`), the distance used by
/// [`da_pl_base_check_kinopio_wait_bg`].
pub(crate) const W18_TEN: f32 = 10.0;

/// `-10.0f` at `0x8042B978` (`r2 - 0x7708`).
pub(crate) const W18_NEG_TEN: f32 = -10.0;

/// `-16.0f` at `0x8042B974` (`r2 - 0x770C`).
pub(crate) const W18_NEG_SIXTEEN: f32 = -16.0;

/// `16.0f` at `0x8042B87C` (`r2 - 0x7804`), the per-slot spacing.
pub(crate) const W18_SIXTEEN: f32 = 16.0;

/// `-34.0f` at `0x8042B970` (`r2 - 0x7710`).
pub(crate) const W18_NEG_THIRTY_FOUR: f32 = -34.0;

/// `32.0f` at `0x8042B95C` (`r2 - 0x7724`), the per-actor spacing removed by
/// [`da_pl_base_get_demo_goal_land_pos`] once more than one player slot is active.
pub(crate) const W18_THIRTY_TWO: f32 = 32.0;

/// `80.0f` at `0x8042B97C` (`r2 - 0x7704`).
pub(crate) const W18_EIGHTY: f32 = 80.0;

/// `85.0f` at `0x8042B96C` (`r2 - 0x7714`).
pub(crate) const W18_EIGHTY_FIVE: f32 = 85.0;

/// `107.0f` at `0x8042B9A0` (`r2 - 0x76E0`), the ground probe radius.
pub(crate) const W18_ONE_HUNDRED_SEVEN: f32 = 107.0;

/// `112.0f` at `0x8042B98C` (`r2 - 0x76F4`).
pub(crate) const W18_ONE_HUNDRED_TWELVE: f32 = 112.0;

/// `3000.0f` at `0x8042B988` (`r2 - 0x76F8`).
pub(crate) const W18_THREE_THOUSAND: f32 = 3000.0;

/// `5500.0f` at `0x8042B990` (`r2 - 0x76F0`).
pub(crate) const W18_FIVE_THOUSAND_FIVE_HUNDRED: f32 = 5500.0;

/// `-0.28f` at `0x8042B9A4` (`r2 - 0x76DC`), the gravity step.
pub(crate) const W18_GRAVITY: f32 = f32::from_bits(0xBE8F_5C29);

/// `4.928f` at `0x8042B998` (`r2 - 0x76E8`).
pub(crate) const W18_STEP_4_928: f32 = f32::from_bits(0x409D_B22D);

/// `5.128f` at `0x8042B994` (`r2 - 0x76EC`).
pub(crate) const W18_STEP_5_128: f32 = f32::from_bits(0x40A4_1894);

/// `1.2f` at `0x8042B9A8` (`r2 - 0x76D8`), the landing-rise scale.
pub(crate) const W18_RISE_SCALE: f32 = f32::from_bits(0x3F99_999A);

// ---------------------------------------------------------------------------
// Host-side wrappers for mixed float/integer calls
// ---------------------------------------------------------------------------

/// Returns the stage record for the active player slot, or `0` when its
/// `+0x2C` word is clear.
///
/// `r13 - 0x57E8` holds the record table, `r13 - 0x54B8` the four-player
/// array, and `+0x120E` the active slot index; the stride is `0x3B0`.
pub(crate) unsafe fn w18_stage_record() -> usize {
    let table = platform::read_u32(W18_STAGE_TABLE_80429E98) as usize;
    let players = platform::read_u32(PLAYER_ARRAY_8042A1C8) as usize;
    let index = DScStage::at(players).unk_120e() as usize;
    let record = table + index * 0x3B0;
    if PlUnkRecord3b0::at(record as usize).unk_2c() == 0 {
        0
    } else {
        record
    }
}

/// Calls `0x800757B0`, the ground/height probe with signature
/// `(f32 *input, f32 *output, u32 terrain, u32 flag, u32 mask) -> u32`.
///
/// The return value is non-zero when the probe found ground.
pub(crate) unsafe fn w18_ground_probe(
    input: *const f32,
    output: *mut f32,
    terrain: u32,
    flag: u32,
    mask: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(0x8007_57B0usize, fn(u32, u32, u32, u32, u32) -> u32);
    function(input as u32, output as u32, terrain, flag, mask)
}

/// Calls `0x80075270`, the single-axis height query with signature
/// `(f32 x, u32 terrain, f32 *height) -> u32`.
// observed 0x800525C4/0x80075298: `f2` is the probe y, read by the callee.
pub(crate) unsafe fn w18_height_query(x: f32, y: f32, terrain: u32, height: *mut f32) -> u32 {
    let function = crate::platform::guest_fn!(0x8007_5270usize, fn(f32, f32, u32, u32) -> u32);
    function(x, y, terrain, height as u32)
}

/// Calls `0x80071A60`, the animation-result query with signature
/// `(f32 a, f32 b, u32 anim, u32 position, u32 terrain, u32 *out) -> u32`.
pub(crate) unsafe fn w18_anim_query(
    a: f32,
    b: f32,
    anim: usize,
    position: usize,
    terrain: u32,
    out: *mut u32,
) -> u32 {
    let function = crate::platform::guest_fn!(0x8007_1A60usize, fn(f32, f32, u32, u32, u32, u32) -> u32);
    function(a, b, anim as u32, position as u32, terrain, out as u32)
}

/// Calls `0x800714D0`, the first alternate animation-result query.
pub(crate) unsafe fn w18_anim_query_alt1(anim: usize, position: usize, out: *mut u32) -> u32 {
    platform::call3(
        0x8007_14D0,
        anim as u32,
        position as u32,
        out as u32,
    )
}

/// Calls `0x800717A0`, the second alternate animation-result query.
pub(crate) unsafe fn w18_anim_query_alt2(anim: usize, position: usize, out: *mut u32) -> u32 {
    platform::call3(
        0x8007_17A0,
        anim as u32,
        position as u32,
        out as u32,
    )
}

// ===========================================================================
// Wave 22 - player action-state handlers, damage gate and effect slots
//
// Twenty-four fixed-address functions in `0x80048C70..0x80053700`. They are
// the per-frame handlers the gameplay player selects from its `+0x3F4` state
// byte, the jump/landing attack poses (`+0x14A4`/`+0x14A8`), the two damage
// gates, and five repeated model-effect records starting at `+0x148`.
//
// The group is a continuation of the Wave-14 attack cluster
// (`0x800480D0..0x80048E40`) and the Wave-18 landing cluster
// (`0x8004E040..0x80052500`); the Rust bodies live here because they all read
// the same gameplay-player object.
//
// All addresses are DOL virtual addresses. `r2 = 0x80433080` and
// `r13 = 0x8042F680`. The `0x80370Dxx`/`0x803711xx` vectors are BSS and are
// read at runtime; the `0x8042B8xx` floats are file constants in
// `work/dol/main.elf`.
//
// Several bodies in this wave needed the raw instruction stream to settle a
// branch or argument that the Ghidra C prints differently; those places are
// called out in the function comments and in
// `docs/COVERAGE_WAVE22_PLAYER.md`.
//
// unknown: the gameplay names of effect ids 0x07, 0x11, 0x12, 0x13, 0x17,
// 0x56, 0x57, 0x59 and 0x8F; only their vector addresses, third float and id
// are observed.
// unknown: the meaning of the five model-effect records at +0x148..+0x1384;
// their release call 0x8008C380 and their +0x30/+0x34 fields are exact.
// unknown: the roles of 0x80429F50 (four-entry frame/actor array) and the
// scene object at 0x80429E00; the fields read here are exact.
// ===========================================================================

// ---------------------------------------------------------------------------
// Shared constants
// ---------------------------------------------------------------------------

/// `0.0f`: the "no speed" value at `0x8042B878` (`r2 - 0x7808`).
pub(crate) const W22_ZERO: f32 = 0.0;

/// `4.0f` at `0x8042B8AC` (`r2 - 0x77D4`).
pub(crate) const W22_FOUR: f32 = 4.0;

/// `-4.0f` at `0x8042B8E0` (`r2 - 0x77A0`).
pub(crate) const W22_NEG_FOUR: f32 = -4.0;

/// `-2.0f` at `0x8042B8D8` (`r2 - 0x77A8`).
pub(crate) const W22_NEG_TWO: f32 = -2.0;

/// `-6.0f` at `0x8042B8D4` (`r2 - 0x77AC`).
pub(crate) const W22_NEG_SIX: f32 = -6.0;

/// `0.1f` at `0x8042B8D0` (`r2 - 0x77B0`).
pub(crate) const W22_TENTH: f32 = f32::from_bits(0x3DCC_CCCD);

/// `-1.9f` at `0x8042B99C` (`r2 - 0x76E4`).
pub(crate) const W22_NEG_ONE_POINT_NINE: f32 = f32::from_bits(0xBFF3_3333);

/// `0.7f` at `0x8042B8F4` (`r2 - 0x778C`), the target-height scale in
/// [`da_pl_base_execute_demo_goal_pole`].
pub(crate) const W22_SEVEN_TENTHS: f32 = f32::from_bits(0x3F33_3333);

/// First float of the `0x11` effect vector at `0x80370E98`.
pub(crate) const W22_EFFECT_80370E98: usize = 0x8037_0E98;
/// Second float of the `0x11` effect vector at `0x80370E9C`.
pub(crate) const W22_EFFECT_80370E9C: usize = 0x8037_0E9C;

/// First float of the `0x12` effect vector at `0x80370EA4`.
pub(crate) const W22_EFFECT_80370EA4: usize = 0x8037_0EA4;
/// Second float of the `0x12` effect vector at `0x80370EA8`.
pub(crate) const W22_EFFECT_80370EA8: usize = 0x8037_0EA8;

/// First float of the `0x13` effect vector at `0x80370EB0`.
pub(crate) const W22_EFFECT_80370EB0: usize = 0x8037_0EB0;
/// Second float of the `0x13` effect vector at `0x80370EB4`.
pub(crate) const W22_EFFECT_80370EB4: usize = 0x8037_0EB4;

/// First float of the `0x07` effect vector at `0x80370E20`.
pub(crate) const W22_EFFECT_80370E20: usize = 0x8037_0E20;
/// Second float of the `0x07` effect vector at `0x80370E24`.
pub(crate) const W22_EFFECT_80370E24: usize = 0x8037_0E24;

/// First float of the `0x56` effect vector at `0x803711D4`.
pub(crate) const W22_EFFECT_803711D4: usize = 0x8037_11D4;
/// Second float of the `0x56` effect vector at `0x803711D8`.
pub(crate) const W22_EFFECT_803711D8: usize = 0x8037_11D8;

/// First float of the `0x57` effect vector at `0x803711E0`.
pub(crate) const W22_EFFECT_803711E0: usize = 0x8037_11E0;
/// Second float of the `0x57` effect vector at `0x803711E4`.
pub(crate) const W22_EFFECT_803711E4: usize = 0x8037_11E4;

/// First float of the `0x59` effect vector at `0x803711F8`.
pub(crate) const W22_EFFECT_803711F8: usize = 0x8037_11F8;
/// Second float of the `0x59` effect vector at `0x803711FC`.
pub(crate) const W22_EFFECT_803711FC: usize = 0x8037_11FC;

/// First float of the `0x8F` effect vector at `0x80371480`.
pub(crate) const W22_EFFECT_80371480: usize = 0x8037_1480;
/// Second float of the `0x8F` effect vector at `0x80371484`.
pub(crate) const W22_EFFECT_80371484: usize = 0x8037_1484;

/// Animation-name string at `0x8035451C` (`&DAT_8035451c`), started when
/// [`da_pl_base_set_player_jump_dai`] accepts a hit.
pub(crate) const W22_ANIM_NAME_8035451C: usize = 0x8035_451C;

/// Animation-name string at `0x8035439C` (`&DAT_8035439c`), started by
/// [`da_pl_base_hip_action_to_stoop`] when the target query succeeds.
pub(crate) const W22_ANIM_NAME_8035439C: usize = 0x8035_439C;

/// Static dispatch records at `0x80307C54`, selected by the attack pose at
/// `player + 0x14A4` in [`da_pl_base_execute_state_hip_attack`]. Each record is 12 bytes; the first
/// two words are read by `0x802DCBFC`, the third is its jump base.
pub(crate) const W22_POSE_TABLE_80307C54: usize = 0x8030_7C54;

/// SDA pointer at `0x80429F50` (`r13 - 0x5730`): the four-entry frame/actor
/// array. Entry `i` is read from `array + 4 + i * 4` in [`da_pl_base_update_ending_dance`].
pub(crate) const W22_FRAME_ARRAY_80429F50: usize = 0x8042_9F50;

/// SDA pointer at `0x80429E00` (`r13 - 0x5880`): the scene object whose
/// `+0x48` float is compared with the player X in [`da_pl_base_update_ending_dance`].
pub(crate) const W22_SCENE_80429E00: usize = 0x8042_9E00;

/// SDA byte at `0x8042A21F` (`r13 - 0x5461`): a global enable byte checked by
/// the damage gate in [`da_pl_base_update_ending_dance`] and by [`da_pl_base_hip_action_stand_normal`].
pub(crate) const W22_MODE_8042A21F: usize = 0x8042_A21F;

/// Player action-pose id at `+0x14A4` (also used as the index into
/// [`W22_POSE_TABLE_80307C54`]).
pub(crate) const W22_ATTACK_POSE: usize = 0x14A4;

/// Player action-state id at `+0x14A8`.
pub(crate) const W22_ACTION_STATE: usize = 0x14A8;

/// Player motion-state byte at `+0x3F4` (`0..=8`).
pub(crate) const W22_MOTION_STATE: usize = 0x3F4;

/// Player action timer at `+0x145C`.
pub(crate) const W22_TIMER_145C: usize = 0x145C;

/// First of five 0x100-byte model-effect records; the others are at
/// `+0x1164`, `+0x1208`, `+0x12AC` and `+0x1350`.
pub(crate) const W22_EFFECT_SLOT_0: usize = 0x148;

/// Stride between the five model-effect records (`0x1164 - 0x148`).
pub(crate) const W22_EFFECT_SLOT_1: usize = 0x1164;
pub(crate) const W22_EFFECT_SLOT_2: usize = 0x1208;
pub(crate) const W22_EFFECT_SLOT_3: usize = 0x12AC;
pub(crate) const W22_EFFECT_SLOT_4: usize = 0x1350;

// ---------------------------------------------------------------------------
// Local helpers
// ---------------------------------------------------------------------------

/// Returns the effect interface object mounted at `[[player + 0xDE8] + 4]`.
///
/// Every effect call in this section uses that object and its virtual `+0x5C`
/// three-float method.
pub(crate) unsafe fn w22_effect_interface(player: usize) -> usize {
    crate::game::layouts::DPyMdlMng::at(DaPlBase::at(player as usize).model_mng() as usize).model() as usize
}

/// Calls `0x800728C0`, the ground query used by [`da_pl_base_set_player_jump_dai`].
///
/// The original takes `(anim_controller, xyz_in, height_out)` and returns
/// non-zero when the query found ground. The Ghidra C prints a `void` return,
/// but the caller tests `r3`.
pub(crate) unsafe fn w22_ground_query(anim: usize, position: *const f32, out: *mut f32) -> u32 {
    let function = crate::platform::guest_fn!(0x8007_28C0usize, fn(u32, u32, u32) -> u32);
    function(anim as u32, position as u32, out as u32)
}

// ===========================================================================
// Wave 289 lane E (`_E289`) - gap batch 19, player-band bodies
// ===========================================================================
//
// Three untabled bodies from `work/wave266/e_candidates.tsv`, re-walked against
// `work/dol/main.elf`. Selection: `work/wave289/e_pick.mjs`; independent
// re-walk: `work/wave289/e_verify.mjs` / `e_verify.txt`. All three start with
// `9421FFF0`, each descent ends on exactly one `blr`, none overlaps a
// documented extent and none is a pointer-run interior.

/// `0x803544DC`: interface name passed to slot `+0x294` by [`da_pl_base_set_jump_dai_ride`].
///
/// `// inferred:` the neighbouring [`IFACE_NAME_8035431C`] is the same kind of
/// name pointer; this one is not named in any existing document.
pub(crate) const W289_IFACE_NAME_803544DC: u32 = 0x8035_44DC;

/// Restarts the attack pose unless the movement bit or the ground flag holds.
///
/// If the `+0xEA4` movement object has bit 1 set, or bit 0 of the `+0x10D4`
/// flag word is set, the body tail-runs [`da_pl_base_set_hip_attack_stand_normal`] (attack pose 4). When
/// both are clear it instead requests the `0x8035431C` animation through the
/// actor's `+0x294` slot and returns without touching the pose.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800494D0`.
/// - Extent: `0x800494D0..0x80049540` (112 bytes, 27 words), ending at the
///   `blr` at `0x8004953C`; the next body starts at `0x80049540`
///   ([`da_pl_base_hip_action_stand_normal`]).
/// - Reach: no `b` or `bl` in the executable segments targets it. One data
///   word names it: `0x80307C80`, a handler slot of the `0x80307C54`-style
///   record pair used by [`da_pl_base_hip_action_ready`] (`0x80307C5C` names that body); the
///   other record words are `0`/`-1`, so it is an isolated slot, not a
///   pointer-run interior.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `stw r31,0xC(r1)`; `mr r31,r3`; `addi r3,r3,0xEA4`;
///   `bl 0x8005E500`; `cmpi cr0,0,r3,0`; `40820034 bc 4,2` (`bne`, to
///   `0x80049524`); `lwz r0,0x10D4(r31)`; `rlwinm. r0,r0,0,31,31`;
///   `40820028 bc 4,2` (`bne`, to `0x80049524`); `lwz r12,0x60(r31)`;
///   `lis r4,0x8035`; `mr r3,r31`; `li r5,0`; `lwz r12,0x294(r12)`;
///   `addi r4,r4,0x431C` (`0x8035431C`); `mtctr r12`; `4E800421 bcctrl 20,0l`
///   (virtual call, falls through); `b 0x8004952C`; arm `0x80049524`:
///   `mr r3,r31`; `bl 0x80049050`; epilogue; `4E800020 blr`.
/// - Polarity re-checked from the raw bits: `bc 4,2` is `bf cr0.eq`, so a
///   **non-zero** movement bit or a **set** `+0x10D4` bit 0 takes the
///   [`da_pl_base_set_hip_attack_stand_normal`] arm.
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Either [`da_pl_base_set_hip_attack_stand_normal`] or one virtual `+0x294` name call.
///
/// # Safety
/// `player + 0xEA4` must be readable and `player + 0x60` must hold a live
/// actor vtable when the name arm runs.
///
/// # Confidence
/// high - every gate, the two literal names and both arms are visible in the
/// byte stream.
///
/// Symbol: `daPlBase_c::HipAction_Ground()`
pub unsafe fn da_pl_base_hip_action_ground(player: usize) {
    let moving = d_ac_py_key_button_down((player + ACTOR_MOVE_STATE) as usize) != 0;
    if moving || (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1) != 0 {
        da_pl_base_set_hip_attack_stand_normal(player);
    } else {
        let _ = call_actor_slot3(player, 0x294, IFACE_NAME_8035431C, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x80049A40 - gate the 0x803544DC animation on flag 0x45
// ---------------------------------------------------------------------------

/// Requests the `0x803544DC` animation when event flag `0x45` and bit 1 are
/// clear, and reports whether the request ran.
///
/// A set event flag `0x45` returns `0` immediately. With the flag clear, bit 1
/// of `+0x10D4` is tested: a **set** bit returns `0`, a clear bit performs the
/// `+0x294` name call and returns `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80049A40`.
/// - Extent: `0x80049A40..0x80049AB0` (112 bytes, 27 words), ending at the
///   `blr` at `0x80049AAC`; the next body starts at `0x80049AB0`
///   ([`da_pl_base_initialize_state_jump_dai`]).
/// - Reach: no `b`/`bl` in the main image; `d_enemiesNP` calls it from
///   `0x80A9657C`. No data word names it.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `li r4,0x45`;
///   `stw r0,0x14(r1)`; `stw r31,0xC(r1)`; `mr r31,r3`; `bl 0x80056CF0`;
///   `cmpi cr0,0,r3,0`; `40820010 bc 4,2` (`bne`, return `0`);
///   `lwz r0,0x10D4(r31)`; `rlwinm. r0,r0,0,30,30`; `4182000C bc 12,2`
///   (`beq`, to the name arm); `li r3,0`; `b` epilogue; name arm:
///   `lwz r12,0x60(r31)`; `lis r4,0x8035`; `mr r3,r31`; `li r5,0`;
///   `lwz r12,0x294(r12)`; `addi r4,r4,0x44DC` (`0x803544DC`);
///   `mtctr r12`; `4E800421 bcctrl 20,0l`; `li r3,1`; epilogue; `blr`.
/// - Polarity re-checked: `bc 4,2` skips on a non-zero flag, and `bc 12,2`
///   (`bt cr0.eq`) enters the name arm only when the extracted bit 30 (mask
///   `0x2`) is zero.
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when the name call ran, `0` when either gate blocked it.
///
/// # Side effects
/// At most one virtual `+0x294` call.
///
/// # Safety
/// `player + 0x10D4` must be readable and the actor vtable live on the name
/// arm.
///
/// # Confidence
/// high - the flag id, the mask and the return values are literal.
///
/// Symbol: `daPlBase_c::setJumpDaiRide()`
pub unsafe fn da_pl_base_set_jump_dai_ride(player: usize) -> u32 {
    if da_pl_base_is_status(player, 0x45) != 0 {
        return 0;
    }
    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 2) != 0 {
        return 0;
    }
    let _ = call_actor_slot3(player, 0x294, W289_IFACE_NAME_803544DC, 0);
    1
}

// ===========================================================================
// Wave 39 constants (0x800534B0..0x8005D090) - effect-record binders,
// history shift registers, movement-bit stubs and slot-array leaves.
// ===========================================================================

/// `0x8008C3E0` - `(record, player, word)` effect-record binder. The five
/// calls in [`da_pl_base_init_collision`] hit exactly the five record slots (`+0x148`,
/// `+0x1164`, `+0x1208`, `+0x12AC`, `+0x1350`) that [`da_pl_base_set_cc_at_body`] copies
/// the transform into. `// unknown:` gameplay role beyond the call shape.
pub(crate) const EFFECT_RECORD_BIND: usize = 0x8008_C3E0;

/// `0x8008C2C0` - one-argument reset for one effect record, called by
/// [`da_pl_base_clear_cc_data`] on the same five slots as [`EFFECT_RECORD_BIND`].
pub(crate) const EFFECT_RECORD_RESET: usize = 0x8008_C2C0;

/// `0x8008C330` - one-argument stop for one effect record, called by
/// [`da_pl_base_entry_collision`] on the records whose mode byte is non-zero.
pub(crate) const EFFECT_RECORD_STOP: usize = 0x8008_C330;

/// `0x8015F480` - the `(f64, f64, ptr)` range helper behind
/// `thunk_FUN_8015F480` in [`da_pl_base_calc_reduction_scale`]. `// unknown:` exact gameplay role.
pub(crate) const RANGE_F64_CALL: usize = 0x8015_F480;

/// `0x802EEB60` / `0x802EEB70` - the two `f32` tables read pairwise by
/// [`da_pl_base_calc_reduction_scale`] with `index = (count - 1) * 4` in the `+0x394 == 3` state.
/// `// observed:` first entries re-read from `work/dol/main.elf`.
pub(crate) const RANGE_LO_TABLE_802EEB60: usize = 0x802E_EB60;
pub(crate) const RANGE_HI_TABLE_802EEB70: usize = 0x802E_EB70;

/// `0x802EEB80` - the `f32` scale table read by [`da_pl_base_get_water_check_pos_y`] with the low
/// byte of the slot `+0xE8` result. `// observed:` starts `4.0`, `8.0`, `16.0`.
pub(crate) const SCALE_TABLE_802EEB80: usize = 0x802E_EB80;

/// `0x80065FC0` - `// unknown:` predicate called by [`da_pl_base_is_carry_obj_bg_carried`] with the
/// entry word and `0`.
pub(crate) const ENTRY_PREDICATE: usize = 0x8006_5FC0;

/// `0x8042BAE8` - flag-mask `u32` table at `r2 - 0x7698` read by
/// [`da_pl_base_check_bg_cross_wall`]. `// observed:` entries re-read from `work/dol/main.elf`.
pub(crate) const FLAG_MASK_TABLE_8042BAE8: usize = 0x8042_BAE8;

/// Calls the `(f64, f64, ptr)` helper at `addr` and returns its `u32` result.
///
/// The two floats are the PowerPC `f1`/`f2` (or `f2`/`f3`) doubles.
///
/// # Safety
/// `addr` must point to a function with this exact ABI.
pub(crate) unsafe fn call_f64_u32(addr: usize, a: f64, b: f64, c: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f64, f64, u32) -> u32);
    function(a, b, c)
}

// ===========================================================================
// Wave 49 - the +0x1088 scratch-word rotate, the +0xDEC interface dispatch
// wrappers, the saturating counter bytes, the +0x3B0 bit/slot writer, the
// 12-byte track-entry table initialisers and the remaining movement-bit leaves
// (0x80056370..0x8005E610).
// ===========================================================================

/// `player + 0xDEC` - embedded interface object whose first word is its vtable
/// pointer. All four dispatch wrappers below call through this receiver.
pub(crate) const INTERFACE_0DEC: usize = 0x0DEC;

/// `0x8019A6D0` - effect spawner with an `f64` position in `f1`, the interface
/// object in `r3` and the effect id in `r4`. Shape shared with
/// `src/game/worldmap.rs`; `// inferred:` from the Ghidra prototype.
pub(crate) const SPAWN_8019A6D0: usize = 0x8019_A6D0;

/// `0x802B9280` - shared deallocator used across the sound and player code.
pub(crate) const DEALLOC_802B9280: usize = 0x802B_9280;

/// `0x8005DC80` - `(entry)` clear of one 12-byte track entry. `// unknown:` the
/// body reads a constant through `r2` and is not translated here; the call shape
/// is exact.
pub(crate) const TRACK_CLEAR_8005DC80: usize = 0x8005_DC80;

/// `0x8005DDC0` - `(entry, 0)` constructor for the track table. `// unknown:`
/// the body contains paired-single code; the two-argument call is exact.
pub(crate) const TRACK_CONSTRUCT_8005DDC0: usize = 0x8005_DDC0;

/// `0x802F1364` - base of the `0x24`-byte records copied into each 12-byte
/// track entry by [`d_py_anm_hio_reset_param`]. Only the first two words are read.
pub(crate) const TRACK_RECORD_TABLE_802F1364: usize = 0x802F_1364;

/// Stride of one track entry (`+0x00` byte, `+0x04`/`+0x08` two words).
pub(crate) const TRACK_ENTRY_STRIDE: usize = 0x0C;

/// Stride of one record in the `0x802F1364` table.
pub(crate) const TRACK_RECORD_STRIDE: usize = 0x24;

/// Number of entries in the track table (`0x84C / 0xC`).
pub(crate) const TRACK_ENTRY_COUNT: u32 = 0xB1;

/// Byte span cleared and re-seeded by [`d_py_anm_main_hio_ctor`].
pub(crate) const TRACK_TABLE_SPAN: usize = 0x84C;

/// Calls `(f64, u32, u32, u32)` and ignores the result.
///
/// # Safety
/// `addr` must point to a function with this exact EABI prototype.
pub(crate) unsafe fn call_f64_u32_u32_u32(addr: usize, value: f64, a: u32, b: u32, c: u32) {
    let function = crate::platform::guest_fn!(addr, fn(f64, u32, u32, u32));
    function(value, a, b, c);
}

/// Calls `vtable[slot]` on an interface object with two extra arguments.
///
/// # Safety
/// `object` must start with a vtable pointer and `slot` must name a method
/// taking `(object, arg1, arg2)`.
pub(crate) unsafe fn call_interface_slot2(object: usize, slot: usize, arg1: u32, arg2: u32) -> u32 {
    let vtable = platform::read_u32(object) as usize;
    let method = platform::read_u32(vtable + slot) as usize;
    platform::call3(method, object as u32, arg1, arg2)
}

/// Calls `vtable[slot]` on an interface object with three extra arguments.
///
/// # Safety
/// `object` must start with a vtable pointer and `slot` must name a method
/// taking `(object, arg1, arg2, arg3)`.
pub(crate) unsafe fn call_interface_slot3(
    object: usize,
    slot: usize,
    arg1: u32,
    arg2: u32,
    arg3: u32,
) -> u32 {
    let vtable = platform::read_u32(object) as usize;
    let method = platform::read_u32(vtable + slot) as usize;
    platform::call4(method, object as u32, arg1, arg2, arg3)
}

// ===========================================================================
// Wave 63 - four-slot player manager and the 0x8005E6xx movement-bit leaves.
//
// The manager is a small state machine over the four gameplay players. The SDA
// byte at `0x80429CA8` holds one presence bit per slot, `0x8005FB90` maps a
// slot index to its player object, and the state word at `+0x08` walks the
// request values `0` -> `1` -> `2` (plus the `3`/`5` branches of
// [`hash_24_db397_c_f4_dd5_a39`]). `+0x8C` caches the first slot currently in the "damage or
// held" state and holds `-1` while no slot qualifies.
//
// The second group reads the movement-flag halfwords at `+0x04`/`+0x06`: three
// four-byte thunks into already-translated leaves, the `+0x17`/`+0x18` byte
// accessors, the attribute-mask set/clear quartet on `+0x0C`/`+0x0E`/`+0x10`,
// the 10-word record scan at `0x8005E8B0`, and one five-argument spawn wrapper.
// ===========================================================================

// ---------------------------------------------------------------------------
// Wave-63 SDA globals and shared entry points
// ---------------------------------------------------------------------------

/// SDA byte at `0x80429CA8` (`r13 - 0x59D8`): one presence bit per player slot.
/// Bit `i` is set while slot `i` exists. Every four-slot loop below tests it
/// before resolving the slot through `0x8005FB90`.
pub(crate) const SDA_SLOT_MASK_80429CA8: usize = 0x8042_9CA8;

/// Slot-object lookup `0x8005FB90`: index in `r3`, player object (or zero) out.
///
/// `// unknown:` not translated here. The export types its callee `0x8005F900`
/// as `void` although the caller consumes that callee's `r3`, so the accessor's
/// own contract cannot be stated honestly from the C alone. Every call below
/// therefore goes through [`crate::platform::call1`] with the index.
pub(crate) const SLOT_LOOKUP_8005FB90: usize = 0x8005_FB90;

/// State request `0x8005B5C0`: stores its second and third arguments at `+0x04`
/// and `+0x08` of the manager (the "pending" state pair).
pub(crate) const SLOT_REQUEST_8005B5C0: usize = 0x8005_B5C0;

/// State compare `0x8005B630`: returns `1` when the pending word at `+0x04`
/// equals its second argument and `+0x08` equals its third.
pub(crate) const SLOT_STATE_IS_8005B630: usize = 0x8005_B630;

/// Actor spawn `0x80064610`. The export types it `void`, but the word the
/// caller keeps is the `r3` left by its tail call to `0x8006CA80`; the
/// reconstruction keeps [`crate::platform::call5`]'s result for that reason.
pub(crate) const SPAWN_80064610: usize = 0x8006_4610;

// ---------------------------------------------------------------------------
// 0x8005CCD0 - request a manager state transition
// ---------------------------------------------------------------------------

/// Applies one of the five state requests to the manager.
///
/// | request | action | new `+0x08` |
/// |---:|---|---:|
/// | `0` | request `(4, 0)` | unchanged (`1`) |
/// | `1` | commit `(4, 0)` if it is the pending pair | `1` |
/// | `2` | request `(5, 0)` | unchanged (`3`) |
/// | `3` | needs [`da_py_demo_mng_is_land_all`] and commit `(5, 2)` | `3` |
/// | `4` | commit `(5, 4)` | `5` |
///
/// # Original
/// - Ghidra: `FUN_8005CCD0` at `0x8005CCD0` (252 bytes)
/// - Symbol: `hash_24DB397C_F4DD5A39`
/// - Evidence: `work/ghidra/main-gb/export/8005ccd0_FUN_8005ccd0.c`
///
/// # Arguments
/// - `manager`: manager object.
/// - `request`: request code `0..=4`; other values return `0`.
///
/// # Returns
/// `1` when the request was accepted, `0` when it was rejected.
///
/// # Side effects
/// Writes the request pair through `0x8005B5C0`, or the state word at `+0x08`
/// through a direct store. Calls `0x8005B630` and [`da_py_demo_mng_is_land_all`].
///
/// # Safety
/// `manager` must be writable; the slot objects reached by [`da_py_demo_mng_is_land_all`] must
/// be live.
///
/// # Confidence
/// high - every branch, pair and stored state value is literal.
pub unsafe fn hash_24_db397_c_f4_dd5_a39(manager: usize, request: u32) -> u32 {
    let manager_word = manager as u32;
    match request {
        0 => {
            platform::call3(SLOT_REQUEST_8005B5C0, manager_word, 4, 0);
            1
        }
        1 => {
            if platform::call3(SLOT_STATE_IS_8005B630, manager_word, 4, 0) != 0 {
                PlUnk8005ccd0::at(manager).set_unk_8(1);
                1
            } else {
                0
            }
        }
        2 => {
            platform::call3(SLOT_REQUEST_8005B5C0, manager_word, 5, 0);
            1
        }
        3 => {
            if da_py_demo_mng_is_land_all() != 0
                && platform::call3(SLOT_STATE_IS_8005B630, manager_word, 5, 2) != 0
            {
                PlUnk8005ccd0::at(manager).set_unk_8(3);
                1
            } else {
                0
            }
        }
        4 => {
            if platform::call3(SLOT_STATE_IS_8005B630, manager_word, 5, 4) != 0 {
                PlUnk8005ccd0::at(manager).set_unk_8(5);
                1
            } else {
                0
            }
        }
        _ => 0,
    }
}

// ===========================================================================
// Wave 72 - the attachment table at `+0x442`, its mask driver, and the
// `0x80041xxx..0x80047xxx` lifecycle leaves.
//
// These functions are the bookkeeping half of the gameplay actors: they free
// an object (optionally depth-first through a `+0x30` child chain), keep the
// eight-byte "who is attached to me" table at `+0x442` consistent with the
// per-player presence mask at `+0x440`, and drive the attach/hold state that
// owns the `+0x6EC` mode word and the `+0xEA4` movement sub-object.
// ===========================================================================

/// `+0x440` - one presence bit per gameplay player, index `0..=3`.
pub(crate) const W72_SLOT_MASK: usize = 0x440;

/// `+0x442` - first entry of the eight-byte attachment-id table.
pub(crate) const W72_ATTACH_TABLE: usize = 0x442;

/// `+0x443` - the entry after a table slot; used by remove and compact.
pub(crate) const W72_ATTACH_TABLE_NEXT: usize = 0x443;

/// Number of bytes in the attachment table (`+0x442..+0x449`).
pub(crate) const W72_ATTACH_SLOTS: usize = 8;

/// Sentinel stored in an empty attachment slot.
pub(crate) const W72_ATTACH_EMPTY: u8 = 0xFF;

/// `0x8015F800` - release a state descriptor and return it.
pub(crate) const W72_RELEASE_8015F800: usize = 0x8015_F800;

/// `0x8015F9F0` - release a member object at `member`, then return it.
pub(crate) const W72_MEMBER_RELEASE_8015F9F0: usize = 0x8015_F9F0;

/// `0x8019ABB0` - stop the interface object at `+0xDEC`.
pub(crate) const W72_INTERFACE_STOP_8019ABB0: usize = 0x8019_ABB0;

/// `0x800DAE00` - shut down the material/animation member at `+0x3D0`.
pub(crate) const W72_MEMBER_STOP_800DAE00: usize = 0x800D_AE00;

/// `0x8016A030` - destroy the scene member at `+0x3C8`.
pub(crate) const W72_MEMBER_STOP_8016A030: usize = 0x8016_A030;

/// `0x800671B0` - base-class destructor for this actor family.
pub(crate) const W72_MEMBER_RESET_800671B0: usize = 0x8006_71B0;

/// `0x80069060` - reset the animation member at `+0x3A8`.
pub(crate) const W72_MEMBER_RESET_80069060: usize = 0x8006_9060;

/// `0x800642B0` - destroy the model member of this actor family.
pub(crate) const W72_MEMBER_RESET_800642B0: usize = 0x8006_42B0;

/// `0x80162920` - free a block on the `DAT_80377C48` game heap.
pub(crate) const W72_HEAP_FREE_80162920: usize = 0x8016_2920;

/// `0x8015F340` - step a signed 16-bit angle toward a target.
pub(crate) const W72_ANGLE_STEP_8015F340: usize = 0x8015_F340;

/// `0x8015F200` - proportional angle approach with clamp and snap.
pub(crate) const W72_ANGLE_APPROACH_8015F200: usize = 0x8015_F200;

/// `0x8042B884` (`r2 - 0x77FC`) - signed 16-bit angle table indexed by the
/// byte at `+0x348`.
///
/// `// inferred:` the only reader, [`da_pl_base_get_beside_muki_angle`], masks the index to a byte
/// and scales by two, so the element type is `i16`; the table's contents are
/// not needed to state the access.
pub(crate) const W72_ANGLE_TABLE_8042B884: usize = 0x8042_B884;

/// `0x803542DC` - effect/animation name handed to actor slot `+0x294`.
///
/// `// inferred:` same family as `0x8035425C`, the animation-name string that
/// [`da_pl_base_set_control_demo_wait`] passes to the same actor slot.
pub(crate) const W72_ANIM_NAME_803542DC: usize = 0x8035_42DC;

// ---------------------------------------------------------------------------
// 0x800466F0 - release the member at +0x18, then the object
// ---------------------------------------------------------------------------

/// Releases the member at `+0x18` with `0x8015F9F0` and then, when `destroy` is
/// positive, frees `this`.
///
/// # Original
/// - Ghidra: `FUN_800466F0` at `0x800466F0` (96 bytes)
/// - Symbol: `sStateMgr_c<daPlBase_c, sStateMethodUsr_FI_c, sFStateFct_c, sStateIDChk_c>::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/800466f0_FUN_800466f0.c`
///
/// # Arguments
/// - `this`: object to tear down, or `0`.
/// - `destroy`: free the object only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and may call `0x802B9280(this)`.
///
/// # Safety
/// `this + 0x18` must be a live helper object when `this` is non-zero.
///
/// # Confidence
/// high - the same shape is already translated as `object_destroy_member_and_free_80601ef0` in this file.
pub unsafe fn s_state_mgr_da_pl_base_c_s_state_method_usr_fi_c_s_f_state_fct_c_s_state_id_chk_dtor(this: usize, destroy: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            platform::call2(W72_MEMBER_RELEASE_8015F9F0, (this + 0x18) as u32, 0);
        }
        if destroy > 0 {
            platform::call1(DEALLOC_802B9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80046750 - release the member at +0x18, then the object (second copy)
// ---------------------------------------------------------------------------

/// Second copy of [`s_state_mgr_da_pl_base_c_s_state_method_usr_fi_c_s_f_state_fct_c_s_state_id_chk_dtor`].
///
/// The decompiled body is identical; the
/// recorded size is four bytes larger.
///
/// # Original
/// - Ghidra: `FUN_80046750` at `0x80046750` (100 bytes)
/// - Symbol: `sFStateMgr_c<daPlBase_c, sStateMethodUsr_FI_c>::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/80046750_FUN_80046750.c`
///
/// # Arguments
/// - `this`: object to tear down, or `0`.
/// - `destroy`: free the object only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and may call `0x802B9280(this)`.
///
/// # Safety
/// `this + 0x18` must be a live helper object when `this` is non-zero.
///
/// # Confidence
/// medium - the body matches `FUN_800466F0` line for line, but the four extra
/// bytes are not visible in the decompilation.
pub unsafe fn s_f_state_mgr_da_pl_base_c_s_state_method_usr_fi_dtor(this: usize, destroy: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            platform::call2(W72_MEMBER_RELEASE_8015F9F0, (this + 0x18) as u32, 0);
        }
        if destroy > 0 {
            platform::call1(DEALLOC_802B9280, this as u32);
        }
    }
    this
}

// ===========================================================================
// Wave 74 - the carry/throw manager (`0x8005B0F0..0x8005C210`)
//
// One heap object, installed in SDA `0x80429C94` (`MANAGER_80429C94`, also used
// by [`da_pl_base_set_demo_goal`]) and destroyed by [`da_py_demo_mng_dtor`]. It owns the four actor
// ids of whoever is currently carried or thrown, and drives a small state
// machine through `+0x04` (state) and `+0x08` (phase).
//
// | offset | meaning |
// |---|---|
// | `+0x04` | state word: `1`, `2`, `4`, `5` dispatch to the four handlers |
// | `+0x08` | phase `0`..`5`; [`da_py_demo_mng_execute_goal_demo`] dispatches on it |
// | `+0x0C` | countdown that gates the per-slot work (reloaded with `10`) |
// | `+0x10` | request/flag word (`0x02` gate, `0x08`/`0x10` results) |
// | `+0x18` | cursor over the slot ids, `-1` ends the phase |
// | `+0x1C` | number of occupied slot ids when the phase started |
// | `+0x20..+0x2C` | four actor slot ids, `-1` = empty |
// | `+0x30`/`+0x34`/`+0x38`, `+0x48`/`+0x4C`/`+0x50` | three-float blocks seeded from the SDA word at `0x8042BA18` |
// | `+0x3C` | `0x50`-tick timer |
// | `+0x40`/`+0x41`/`+0x42`/`+0x43` | byte flags |
// | `+0x54` | hold counter |
// | `+0x80`/`+0x84`/`+0x88`..`+0x94` | result counters, `-1` = not set |
//
// The slot ids are resolved through `0x8005FB90` (index in, actor or zero out);
// [`da_py_demo_mng_calc_not_goal_player`] also walks the second table through `0x8005FB70`. Neither
// resolver is translated here, so both are called by address.
// ===========================================================================

// ---------------------------------------------------------------------------
// Wave-74 constants
// ---------------------------------------------------------------------------

/// Class vtable installed at `+0x00` by the manager constructor
/// [`da_py_demo_mng_ctor`] (`DAT_80309718`).
pub(crate) const W74_MANAGER_VTABLE_80309718: usize = 0x8030_9718;

/// SDA word at `0x8042BA18` (`r2 - 0x7668`): the initial value copied into the
/// six "no target" words of [`da_py_demo_mng_init`]. The export only ever moves it
/// verbatim, so its meaning (`// unknown:`) is not part of this pass.
pub(crate) const W74_DEFAULT_8042BA18: usize = 0x8042_BA18;

/// SDA pointer at `0x8042A4A8` (`r13 - 0x51D8`): the `0x58`-byte game-sound
/// object handed to the two sound helpers below. Same global as
/// `crate::audio::ax`'s `SDA_SOUND_OBJECT`.
pub(crate) const W74_SOUND_8042A4A8: usize = 0x8042_A4A8;

/// Resolver `0x8005FB70`: index in, actor (or zero) out, using the second
/// four-entry table at `0x80354E20` rather than `0x80354E10`.
pub(crate) const W74_SLOT_ALT_8005FB70: usize = 0x8005_FB70;

/// Occupied-slot counter `0x8005FFB0`: no arguments, count in `r3`.
pub(crate) const W74_SLOT_COUNT_8005FFB0: usize = 0x8005_FFB0;

/// State handler `0x8005C410` (state word `2`): a 692-byte body that is not
/// part of this pass.
pub(crate) const W74_STATE_2_8005C410: usize = 0x8005_C410;

/// Phase handler `0x8005B8A0` (phase `0`): a 1100-byte body that is not part of
/// this pass.
pub(crate) const W74_PHASE_0_8005B8A0: usize = 0x8005_B8A0;

/// Phase handler `0x8005BFD0` (phase `5`): reads its object through the
/// outlined-prologue artefact (`0x802DCD74`), so it is not translated here.
pub(crate) const W74_PHASE_5_8005BFD0: usize = 0x8005_BFD0;

/// Per-phase vector/tick helper `0x8005C6D0`, called by [`da_py_demo_mng_execute_goal_demo`] after
/// the phase handler.
pub(crate) const W74_TICK_8005C6D0: usize = 0x8005_C6D0;

// ---------------------------------------------------------------------------
// 0x8005C130 - raise flag 0x6B on every reserved slot
// ---------------------------------------------------------------------------

/// Sets event flag `0x6B` on every actor whose slot id is in use.
///
/// In plain English: for the four slot ids at `this + 0x20 .. +0x2C`, skip
/// `-1`, resolve the id through [`da_py_mng_get_ctrl_player`] and, when an actor came back,
/// call [`da_pl_base_on_status`]`(actor, 0x6B)`. It is the flag-`0x6B` twin of
/// [`da_py_demo_mng_set_goal_demo_run_castle`] (flag `0x6D`), without the state-pair store at the head.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8005C130`.
/// - Extent: `0x8005C130..0x8005C194` (100 bytes, 25 words), ending at the
///   `blr` at `0x8005C190`; three zero words follow at
///   `0x8005C194..0x8005C1A0` and the next body starts at `0x8005C1A0`
///   ([`da_py_demo_mng_set_goal_demo_run_castle`]).
/// - Reach: no `b`/`bl` in a REL; the main image reaches it through the tail
///   branch `b@0x8010B2B4` of the `0x8010B2B0` gap body, which loads the
///   player-state global `0x80429C94` into `r3`. No data word names it.
/// - Observed: `9421FFF0 stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `stw r31,0xC(r1)`; `mr r31,r3`; `stw r30,0x8(r1)`; `li r30,0`;
///   loop head `lwz r3,0x20(r31)`; `cmpi cr0,0,r3,-1`;
///   `41820018 bc 12,2` (beq = skip `-1`); `bl 0x8005FB90`;
///   `cmpi cr0,0,r3,0`; `4182000C bc 12,2` (beq = no actor);
///   `li r4,0x6B`; `bl 0x80056C70`; `addi r30,r30,1`; `addi r31,r31,4`;
///   `cmpi cr0,0,r30,4`; `4180FFD4 bc 12,0` (bt cr0.lt = loop); epilogue;
///   `4E800020 blr`.
/// - Decoder note: `bc 12,0` is `bt cr0.lt`; the signed compare is against
///   `4`, so the loop runs exactly four times over the four ids.
/// - Evidence: `work/wave285/e_dis.txt`, `work/wave285/e_refs.txt`.
///
/// # Arguments
/// - `this`: four-slot carry/throw manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four resolver calls and up to four event-flag calls.
///
/// # Safety
/// `this + 0x20 .. +0x30` must be readable and every resolved actor must be
/// accepted by [`da_pl_base_on_status`].
///
/// # Confidence
/// high - the loop bound, the `-1` test and the flag id are literal.
///
/// Symbol: `daPyDemoMng_c::setGoalDemoKimeAll()`
pub unsafe fn da_py_demo_mng_set_goal_demo_kime_all(this: usize) {
    let mut index = 0usize;
    while index < 4 {
        let id = platform::read_i32(this + 0x20 + index * 4);
        if id != -1 {
            let actor = platform::call1(SLOT_LOOKUP_8005FB90, id as u32) as usize;
            if actor != 0 {
                da_pl_base_on_status(actor, 0x6B);
            }
        }
        index += 1;
    }
}

// ===========================================================================
// Wave 87: the remaining `0x80040000` bucket members that the export supports,
// 0x80040600..0x8004A790.
//
// Four families, all part of the same gameplay-actor class that waves 3-74
// worked through:
//
//   * fourteen constant table getters (`0x80040600..0x80042B30`) that publish
//     five different main.dol descriptor addresses - the largest remaining
//     contiguous run in this bucket;
//   * the `0x800435D0` and `0x800436B0` twins of the already-translated
//     [`state_virtual_id_super_id_80041a00`] `+0x30` chain walk and [`state_id_is_same_name_80041ae0`] `prefix:suffix`
//     comparison;
//   * four "reset the member, then free when `destroy > 0`" wrappers
//     (`0x80044E50..0x80046410`) that differ from [`state_virtual_id_destroy_800418c0`] only in the
//     reset callee, plus the `0x80045EF0` sub-object tick;
//   * the flag/state gates and `+0x1464` interface leaves at
//     `0x80046A50..0x80047EE0`, plus the one-store leaf `0x8004A790`.
//
// The two SDA bases are unchanged: `r2 = 0x80433080` and `r13 = 0x8042F680`.
// ===========================================================================

// ---------------------------------------------------------------------------
// Wave 87 addresses and field offsets.
// ---------------------------------------------------------------------------

/// Actor interface object at `+0x1464`; `0x80047390`, `0x80047440` and
/// `0x80047190` dispatch through its vtable.
pub(crate) const W87_ACTOR_INTERFACE: usize = 0x1464;

/// `float` magnitude at `+0x2C8`, compared against `1.0` by two rate gates.
/// `// inferred:` from the `fabs` + `fcmpu` pair; the field is not stored by any
/// translated function.
pub(crate) const W87_MAGNITUDE_02C8: usize = 0x2C8;

/// `r13 - 0x547C` = `0x8042A204`: a mode word that [`da_pl_base_create`] compares
/// against `2`. `// unknown:` which subsystem owns it.
pub(crate) const W87_MODE_8042A204: usize = 0x8042_A204;

/// Move-state reset taking the actor's `+0xEA4` block (Ghidra `FUN_8005E030`).
pub(crate) const W87_MOVE_RESET_8005E030: usize = 0x8005_E030;

/// Move-state mode setter taking the `+0xEA4` block and a mode id
/// (Ghidra `FUN_8005E3B0`, already called by address at `0x8005E3B0`).
pub(crate) const W87_MOVE_MODE_8005E3B0: usize = 0x8005_E3B0;

/// Member reset used by the `0x80046410` teardown wrapper (`FUN_802D7B20`).
pub(crate) const W87_MEMBER_RESET_802D7B20: usize = 0x802D_7B20;

/// State test that gates the flag rewrite in [`da_pl_base_pre_execute`]
/// (`FUN_800643F0`); non-zero means "allowed to continue".
pub(crate) const W87_STATE_TEST_800643F0: usize = 0x8006_43F0;

/// Rate gate called by [`da_pl_base_check_stand_up_roof_on_lift`] (`FUN_80047F10`).
pub(crate) const W87_GATE_80047F10: usize = 0x8004_7F10;

/// `f32` base of the two-entry speed-rate table used when the move state is
/// idle: `r2 - 0x77F0` = `0x8042B890`. `// unknown:` the two values.
pub(crate) const W87_RATE_IDLE_8042B890: usize = 0x8042_B890;

/// `f32` base of the two-entry speed-rate table used when the move state is
/// busy: `r2 - 0x77F8` = `0x8042B888`. `// unknown:` the two values.
pub(crate) const W87_RATE_BUSY_8042B888: usize = 0x8042_B888;

/// `f32` lower clamp for the speed magnitude, `r2 - 0x77E8` = `0x8042B898`.
/// `// unknown:` the value; it is only ever a clamp bound.
pub(crate) const W87_SPEED_CLAMP_LOW: usize = 0x8042_B898;

/// `f32` `1.5` upper clamp for the speed magnitude, `0x8042B89C`
/// (`r2 - 0x77E4`); the same constant this file already names at
/// [`da_pl_base_check_slip`]'s doc block.
pub(crate) const W87_SPEED_CLAMP_HIGH: f32 = 1.5;

/// `f32` `1.0`, `r2 - 0x780C` = `0x8042B874`; the rate gates compare the
/// `+0x2C8` magnitude against it.
pub(crate) const W87_ONE_8042B874: f32 = 1.0;

/// `f32` `3.0`, `r2 - 0x77E0` = `0x8042B8A0`; the animation-rate multiplier in
/// [`da_pl_base_calc_acc_on_ice_lift`].
pub(crate) const W87_THREE_8042B8A0: f32 = 3.0;

/// `f32` `0.0`, `r2 - 0x7808` = `0x8042B878`.
pub(crate) const W87_ZERO_8042B878: f32 = 0.0;

// ---------------------------------------------------------------------------
// Constant table getters, 0x80040600..0x80040630 and 0x80040920..0x80042B30.
//
// Each of these is twelve bytes: `lis`/`addi` of a data address then `blr`. They
// are vtable slots of the actor class that publish a fixed descriptor instead of
// a per-instance value, so the whole body is the address. Two distinct
// descriptors appear: the four `0x80353Axx/0x80353Bxx` tables (one per getter)
// and the single shared `0x80377A04` handler returned by the other ten.
//
// `0x80377A04` is the same constant the `game::bases` lane documents for the
// `0x8066AFF0` family: a main.dol descriptor whose concrete type no surviving
// symbol names.
// ---------------------------------------------------------------------------

/// Returns the constant descriptor address `0x80353AE4`.
///
/// # Original
/// - Ghidra: `FUN_80040600` at `0x80040600` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_WakeupReverse<daEnShell_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80040600_FUN_80040600.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80353AE4`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions; the address is only meaningful as data in the main.dol
/// image.
///
/// # Confidence
/// high - the whole body is `return &DAT_80353ae4`.
pub unsafe fn const_s_state_id_if_base_id_wakeup_reverse_da_en_shell() -> usize {
    0x8035_3AE4
}

/// Returns the constant descriptor address `0x80353B24`.
///
/// # Original
/// - Ghidra: `FUN_80040610` at `0x80040610` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_WakeupTurn<daEnShell_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80040610_FUN_80040610.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80353B24`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80353b24`.
pub unsafe fn const_s_state_id_if_base_id_wakeup_turn_da_en_shell() -> usize {
    0x8035_3B24
}

/// Returns the constant descriptor address `0x80353AA4`.
///
/// # Original
/// - Ghidra: `FUN_80040620` at `0x80040620` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Wakeup<daEnShell_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80040620_FUN_80040620.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80353AA4`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80353aa4`.
pub unsafe fn const_s_state_id_if_base_id_wakeup_da_en_shell() -> usize {
    0x8035_3AA4
}

/// Returns the constant descriptor address `0x80353B64`.
///
/// # Original
/// - Ghidra: `FUN_80040630` at `0x80040630` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DieFall<daEnShell_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80040630_FUN_80040630.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80353B64`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80353b64`.
pub unsafe fn const_s_state_id_if_base_id_die_fall_da_en_shell() -> usize {
    0x8035_3B64
}

/// Returns the shared handler address `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_80040920` at `0x80040920` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Move<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80040920_FUN_80040920.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_move_s_state_id_80040920() -> usize {
    0x8037_7A04
}

/// Returns the shared handler address `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_80040930` at `0x80040930` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Kill<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80040930_FUN_80040930.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_kill_s_state_id() -> usize {
    0x8037_7A04
}

/// Returns the shared handler address `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_80040940` at `0x80040940` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_EatIn<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80040940_FUN_80040940.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_eat_in_s_state_id() -> usize {
    0x8037_7A04
}

/// Returns the shared handler address `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_80040950` at `0x80040950` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_EatNow<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80040950_FUN_80040950.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_eat_now_s_state_id() -> usize {
    0x8037_7A04
}

/// Returns the shared handler address `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_80042AE0` at `0x80042AE0` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Wait<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80042ae0_FUN_80042ae0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_wait_s_state_id() -> usize {
    0x8037_7A04
}

/// Returns the shared handler address `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_80042AF0` at `0x80042AF0` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Go<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80042af0_FUN_80042af0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_go_s_state_id() -> usize {
    0x8037_7A04
}

/// Returns the shared handler address `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_80042B00` at `0x80042B00` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Return<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80042b00_FUN_80042b00.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_return_s_state_id() -> usize {
    0x8037_7A04
}

/// Returns the shared handler address `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_80042B10` at `0x80042B10` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_WaitMoveForever<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80042b10_FUN_80042b10.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_wait_move_forever_s_state_id() -> usize {
    0x8037_7A04
}

/// Returns the shared handler address `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_80042B20` at `0x80042B20` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_MoveForever<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80042b20_FUN_80042b20.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_move_forever_s_state_id() -> usize {
    0x8037_7A04
}

/// Returns the shared handler address `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_80042B30` at `0x80042B30` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_StillForever<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80042b30_FUN_80042b30.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_still_forever_s_state_id() -> usize {
    0x8037_7A04
}

// ===========================================================================
// Wave 88: the four-slot spawn manager, 0x8005E2B0..0x8005FC70.
//
// Twenty-eight bodies in two halves of one subsystem:
//
//   * the movement/action record (`0x8005E2B0..0x8005E690`): the `+0x12`
//     move-bit setter, the `+0x04`/`+0x06` refresh, and the two tests that
//     choose between the `0x400` and `0x200` halfword masks;
//   * the four-slot spawn manager (`0x8005EA60..0x8005FC70`): the reset pair,
//     the `0x80354E10`/`0x80354E20` id tables and their two resolvers, and the
//     per-index byte/word accessors.
//
// Waves 39, 49 and 63 translated the surrounding leaves and the carry/throw
// machine; this pass fills the slot bookkeeping those leaves already call by
// address (`0x8005FB90`, `0x8005FB70`, `0x8005FFB0`).
//
// The two SDA bases are unchanged: `r2 = 0x80433080` and `r13 = 0x8042F680`.
// ===========================================================================

// ---------------------------------------------------------------------------
// Wave 88 shared offsets and call targets
// ---------------------------------------------------------------------------

/// Record stride of the stage/actor records read through
/// [`W18_STAGE_TABLE_80429E98`]; `+0x2C == 0` means "no record".
pub(crate) const W88_RECORD_STRIDE: usize = 0x3B0;

/// `+0x12` halfword of the movement record: the bit per pending action, set by
/// [`d_ac_py_key_on_status`] and cleared by [`d_ac_py_key_off_status`].
pub(crate) const W88_MOVE_MASK: usize = 0x12;

/// `+0x14` byte of the movement record: the "steps taken" counter that
/// [`d_ac_py_key_check_hip_attack`] resets and increments.
pub(crate) const W88_STEP_COUNT: usize = 0x14;

/// `+0x16` byte of the movement record: the "arc started" flag toggled by
/// [`d_ac_py_key_check_hip_attack`].
pub(crate) const W88_ARC_FLAG: usize = 0x16;

/// `+0x19` byte of the movement record: the "result latched" flag written by
/// [`d_ac_py_key_update_end`], [`d_ac_py_key_trigger_eat`] and [`d_ac_py_key_trigger_fire`].
pub(crate) const W88_LATCHED: usize = 0x19;

/// State-record advance `0x8005E840`: returns non-zero when the record may take
/// another step. Called by [`d_ac_py_key_check_hip_attack`]; not translated here.
pub(crate) const W88_ARC_STEP_8005E840: usize = 0x8005_E840;

// ---------------------------------------------------------------------------
// Wave 88 spawn-manager tables
// ---------------------------------------------------------------------------

/// BSS table at `0x80354E10`: four resolver ids (table A), staged by
/// [`da_py_mng_set_player`] and resolved by [`da_py_mng_get_player`].
pub(crate) const W88_SLOT_TABLE_A_80354E10: usize = 0x8035_4E10;

/// BSS table at `0x80354E20`: four actor ids (table B), inserted and removed by
/// [`da_py_mng_set_yoshi`]/[`da_py_mng_release_yoshi`] and resolved by [`da_py_mng_get_yoshi_direct_p`].
pub(crate) const W88_SLOT_TABLE_B_80354E20: usize = 0x8035_4E20;

/// BSS table at `0x80354E40`: 256 per-index words written by [`da_py_mng_set_carry_over_yoshi_info`]
/// and read back by [`da_py_mng_get_yoshi_fruit`].
pub(crate) const W88_INDEX_WORDS_80354E40: usize = 0x8035_4E40;

/// BSS table at `0x80354E50`: the four live slot handles; a zero handle means
/// the slot is free.
pub(crate) const W88_SLOT_HANDLES_80354E50: usize = 0x8035_4E50;

/// BSS table at `0x80354E60`: slot index -> character id. Initialised to
/// `{0, 1, 3, 2}` by [`da_py_mng_init_game`] and used as the index into
/// [`W88_CHAR_FLAGS_80354E80`], [`W88_CHAR_COUNTER_80354E90`] and
/// [`W88_CHAR_AUX_80354EA0`].
pub(crate) const W88_SLOT_CHAR_ID_80354E60: usize = 0x8035_4E60;

/// BSS block at `0x80354E70`: four words cleared by [`da_py_mng_init_game`].
/// `// unknown:` no translated body reads them.
pub(crate) const W88_BLOCK_80354E70: usize = 0x8035_4E70;

/// BSS table at `0x80354E80`: per-character flag words; bit `8` is tested by
/// [`da_py_mng_get_course_in_player_model_type`].
pub(crate) const W88_CHAR_FLAGS_80354E80: usize = 0x8035_4E80;

/// BSS table at `0x80354E90`: per-character counters, reset to `5` by
/// [`da_py_mng_set_default_param`] and counted by the untranslated `0x8005FEF0`.
/// `// inferred:` "remaining lives", from the initial value and the decrement
/// helper `0x8005FED0`.
pub(crate) const W88_CHAR_COUNTER_80354E90: usize = 0x8035_4E90;

/// BSS table at `0x80354EA0`: per-character words cleared by
/// [`da_py_mng_set_default_param`]. `// unknown:` role.
pub(crate) const W88_CHAR_AUX_80354EA0: usize = 0x8035_4EA0;

/// BSS byte array at `0x80429CAC` (`r13 - 0x59D4`), indexed by the caller and
/// written by [`da_py_mng_set_carry_over_yoshi_info`].
pub(crate) const W88_BYTE_ARRAY_80429CAC: usize = 0x8042_9CAC;

/// SDA word at `0x80429CC0` (`r13 - 0x59C0`), cleared by [`da_py_mng_set_default_param`].
/// `// unknown:` role.
pub(crate) const W88_WORD_80429CC0: usize = 0x8042_9CC0;

/// SDA word at `0x80429CE8` (`r13 - 0x5998`), cleared by [`da_py_mng_init_game`].
pub(crate) const W88_WORD_80429CE8: usize = 0x8042_9CE8;

/// SDA word at `0x80429CEC` (`r13 - 0x5994`), cleared by [`da_py_mng_init_game`].
pub(crate) const W88_WORD_80429CEC: usize = 0x8042_9CEC;

/// SDA byte at `0x8042A21C` (`r13 - 0x5464`) returned by [`sc_stage_get_course_in`].
/// `// unknown:` role; it sits three bytes before the mode byte
/// [`W22_MODE_8042A21F`].
pub(crate) const W88_BYTE_8042A21C: usize = 0x8042_A21C;

/// Per-character mode table at `0x802EF308`, read by [`da_py_mng_get_course_in_player_model_type`] when the
/// slot's character flag bit `8` is clear.
pub(crate) const W88_CHAR_MODE_802EF308: usize = 0x802E_F308;

/// Actor-id lookup `0x80162D00`: id in, actor (or zero) out. The same helper
/// [`da_pl_base_update_cloud_move`] uses for its linked-actor lookup.
pub(crate) const W88_RESOLVE_80162D00: usize = 0x8016_2D00;

/// Event-flag lookup `0x80139950`: returns the actor's linked actor when event
/// flag `0x4B` is set, else zero.
pub(crate) const W88_LINKED_80139950: usize = 0x8013_9950;

// ===========================================================================
// Wave 91 - the ride-momentum accumulator, the spawn-slot counter family,
// the post-hit / animation leaves, the record initialisers and the remaining
// one-line wrappers in the 0x80050000 bucket.
//
// The accumulator block at `+0x13F4..+0x1408` is the only new record layout in
// this pass. Nothing outside `0x80053940..0x80053E60` reads it, so its field
// roles are inferred from the four bodies that share it: `+0x13F4` is the
// vertical speed captured at transfer time, `+0x13F8`/`+0x13FC` are the two
// running amounts, `+0x1400` is the last step size, `+0x1404`/`+0x1405` are the
// two "seen" bytes and `+0x1408` is a guard word. Treat those names as
// `// inferred:`.
// ===========================================================================

// ---------------------------------------------------------------------------
// Wave-91 constants
// ---------------------------------------------------------------------------

/// `f32` lower clamp applied to the transferred amount in [`da_pl_base_calc_cc_player_rev`],
/// `r2 - 0x77A4` = `0x8042B8DC`. `// unknown:` the value; the export only
/// establishes that it is the lower bound of the clamp.
pub(crate) const W91_MOMENTUM_LOW_8042B8DC: usize = 0x8042_B8DC;

/// `f32` multiplier applied to the captured vertical speed when the carried
/// amount survives, `r2 - 0x76B8` = `0x8042B9C8`. Also used as the "crouch"
/// multiplier in [`da_pl_base_set_add_lift_speed_f`]. `// unknown:` the value.
pub(crate) const W91_MOMENTUM_KICK_8042B9C8: usize = 0x8042_B9C8;

/// `f32` bias subtracted from a collider's top bound in [`da_pl_base_is_enable_stamp_player_jump`],
/// `r2 - 0x7804` = `0x8042B87C`. `// unknown:` the value.
pub(crate) const W91_FALL_BIAS_8042B87C: usize = 0x8042_B87C;

/// `f32` written to `+0xEC` by [`da_pl_base_set_stamp_reduction`] when the "landed" flag is set,
/// `r2 - 0x77D8` = `0x8042B8A8`. `// inferred:` a landing vertical speed.
pub(crate) const W91_LAND_SPEED_8042B8A8: usize = 0x8042_B8A8;

/// `f32` base impact strength of the `+0x3FC` effect call in [`da_pl_base_set_stamp_player_jump`],
/// `r2 - 0x76B4` = `0x8042B9CC`. `// unknown:` the value.
pub(crate) const W91_HIT_STRENGTH_8042B9CC: usize = 0x8042_B9CC;

/// `f32` replacement strength when the move state is airborne/knocked away,
/// `r2 - 0x779C` = `0x8042B8E4`. `// unknown:` the value.
pub(crate) const W91_HIT_STRENGTH_AIR_8042B8E4: usize = 0x8042_B8E4;

/// `f32` replacement strength when the movement controller reports a brake,
/// `r2 - 0x76B0` = `0x8042B9D0`. `// unknown:` the value.
pub(crate) const W91_HIT_STRENGTH_BRAKE_8042B9D0: usize = 0x8042_B9D0;

/// Four consecutive words copied into the object by [`d_yoshi_model_hio_reset_param`],
/// `r2 - 0x7628` = `0x8042BA58`. The exports of [`d_py_anm_hio_ctor`] and
/// [`d_py_mdl_base_hio_ctor`] read the same block (`0x8042BA54..0x8042BA64`).
/// `// unknown:` the four values.
pub(crate) const W91_RECORD_WORDS_8042BA58: usize = 0x8042_BA58;

/// One word written twice by [`d_py_anm_hio_ctor`], `r2 - 0x762C` = `0x8042BA54`.
/// `// unknown:` the value.
pub(crate) const W91_PAIR_WORD_8042BA54: usize = 0x8042_BA54;

/// `r13 - 0x59D8` = `0x80429CA8`: byte of active spawn slots, one bit per
/// slot, tested by [`da_py_demo_mng_is_all_player_control_demo`]. The per-index byte array at
/// [`W88_BYTE_ARRAY_80429CAC`] starts four bytes later.
pub(crate) const W91_ACTIVE_SLOTS_80429CA8: usize = 0x8042_9CA8;

/// `r13 - 0x59E8` = `0x80429C98`: the manager's acquire/release counter used
/// by [`d_ac_py_hio_speed_ctor`] and [`d_ac_py_hio_speed_dtor`]. `// inferred:` a reference count,
/// from the "construct below two, then bump" shape.
pub(crate) const W91_REFCOUNT_80429C98: usize = 0x8042_9C98;

/// `r13 - 0x59E0` = `0x80429CA0`: the capped counter adjusted by
/// [`da_py_mng_add_num_8005feb0`] and [`da_py_mng_dec_num_8005fed0`]. Wave 88 already named this word as
/// "the `0x80429CA0` count". `// inferred:` a slot-request count, from the
/// `0..=4` range.
pub(crate) const W91_SLOT_COUNT_80429CA0: usize = 0x8042_9CA0;

/// Free/delete routine `0x802B9280`, called by the release wrappers
/// [`d_ac_py_hio_speed_dtor`] and [`d_ac_py_key_dtor`] (the same callee the wave-87 teardown
/// wrappers use).
pub(crate) const W91_FREE_802B9280: usize = 0x802B_9280;

/// Animation-controller reset `0x80075070`, which clears the five words at
/// `controller + 0x58..0x68`. Called by [`da_pl_base_set_press_bg_damage`].
pub(crate) const W91_ANIM_CLEAR_80075070: usize = 0x8007_5070;

/// Collider top bound `0x8008C4D0` = `(area + 0x28) + (area + 0x20) +
/// owner[+0xB0]`.
pub(crate) const W91_BOUND_UPPER_8008C4D0: usize = 0x8008_C4D0;

/// Collider bottom bound `0x8008C4F0` = `(area + 0x20) + owner[+0xB0] -
/// (area + 0x28)`.
pub(crate) const W91_BOUND_LOWER_8008C4F0: usize = 0x8008_C4F0;

/// Collider centre `0x8008C510` = `(area + 0x20) + owner[+0xB0]`.
pub(crate) const W91_BOUND_CENTRE_8008C510: usize = 0x8008_C510;

// ---------------------------------------------------------------------------
// Wave-91 helpers
// ---------------------------------------------------------------------------

/// Calls the actor's vtable slot `+0x3FC` with two floats and the
/// `(player, 1, flag, 0)` tail.
///
/// The export prints the call as
/// `slot(f32, f32, player, 1, flag, 0)`, i.e. the two float arguments travel
/// in `f1`/`f2` and the actor plus three integers in `r3..r6`. Only
/// [`da_pl_base_set_stamp_player_jump`] uses this slot.
///
/// # Safety
/// `player + 0x60` must hold a live vtable and the slot must accept this
/// exact six-argument shape.
pub(crate) unsafe fn w91_call_effect_3fc(player: usize, a: f32, b: f32, flag: u32) -> u32 {
    let vtable = platform::read_u32(player + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
    let method = ActUnkW91CallEffect3fcVtableView::at(vtable).unk_3fc() as usize;
    let function = crate::platform::guest_fn!(method, fn(f32, f32, u32, u32, u32, u32) -> u32);
    function(a, b, player as u32, 1, flag, 0)
}

// The three collider-bound callees return `f32` in `f1` rather than an integer
// in `r3`, so they cannot go through `platform::call1`. Each wrapper below is
// the explicit `extern "C" fn(u32) -> f32` shape instead.

/// Returns the top bound of a collider/area record via `0x8008C4D0`:
/// `(area + 0x28) + (area + 0x20) + owner[+0xB0]`.
///
/// # Safety
/// `area + 4` must point at a live actor with a readable `+0xB0`.
pub(crate) unsafe fn w91_bound_upper(area: usize) -> f32 {
    let function = crate::platform::guest_fn!(W91_BOUND_UPPER_8008C4D0, fn(u32) -> f32);
    function(area as u32)
}

/// Returns the bottom bound of a collider/area record via `0x8008C4F0`:
/// `(area + 0x20) + owner[+0xB0] - (area + 0x28)`.
///
/// # Safety
/// `area + 4` must point at a live actor with a readable `+0xB0`.
pub(crate) unsafe fn w91_bound_lower(area: usize) -> f32 {
    let function = crate::platform::guest_fn!(W91_BOUND_LOWER_8008C4F0, fn(u32) -> f32);
    function(area as u32)
}

/// Returns the centre of a collider/area record via `0x8008C510`:
/// `(area + 0x20) + owner[+0xB0]`.
///
/// # Safety
/// `area + 4` must point at a live actor with a readable `+0xB0`.
pub(crate) unsafe fn w91_bound_centre(area: usize) -> f32 {
    let function = crate::platform::guest_fn!(W91_BOUND_CENTRE_8008C510, fn(u32) -> f32);
    function(area as u32)
}

// ===========================================================================
// Wave 92 - the `daFireBall` state-descriptor installer and its hit helpers,
// the dokan/lift-ice sub-object builders, the `+0x30` chain leaves, the actor
// constructor/destructor pair and the mode-2 frame hook.
//
// Everything below lives in the `0x80040000` bucket, the same bucket as the
// `+0x442` attachment table and the `0x80045710`-style object graph already
// translated by waves 72 and 87. This pass only closes gaps *between* those
// bodies; no new subsystem is opened.
//
// The SDA bases are the ones this module already fixes: `r2 = 0x80433080` and
// `r13 = 0x8042F680`. Every `r2 - k` below is resolved against that base and
// named `W92_*`; the shared float block keeps the wave-91 meanings
// (`0x8042B874` = `1.0f`, `0x8042B878` = `0.0f`).
//
// Two families are deliberately *not* here:
//
// * the `bl 0x802DCD68` / `bl 0x802DCD64` entry stubs at `0x800408F0`,
//   `0x80041BA0`, `0x80041BD0`, `0x80043770`, `0x800437A0` and `0x80045190`,
//   `0x800451C0` - the export prints a three-argument
//   `FUN_802DCFBC(param_2, param_2, param_1)` shape that no call site supports;
// * the thirty-nine twelve-byte getters (`0x80044940`, `0x80044950`,
//   `0x80047270..0x80047380`, `0x8004D6F0..0x8004D810`) that all return the
//   shared handler `0x80377A04`; four representatives are translated so the
//   pattern is on record, the rest are a mechanical bulk item.
// ===========================================================================

// ---------------------------------------------------------------------------
// Wave-92 constants
// ---------------------------------------------------------------------------

/// `0x80377A04` - the shared handler descriptor published by every twelve-byte
/// getter in this bucket (see the wave-87 constant-table note above).
pub(crate) const W92_DEFAULT_HANDLER_80377A04: usize = 0x8037_7A04;

/// `0x8042B734` (`r2 - 0x794C`) - first word of the four-word hit box built by
/// [`cull_check`]. `// unknown:` the value; the export only shows it copied
/// into two adjacent slots.
pub(crate) const W92_HIT_BOX_WORD_A_8042B734: usize = 0x8042_B734;

/// `0x8042B738` (`r2 - 0x7948`) - second word of the same four-word hit box.
/// `// unknown:` the value.
pub(crate) const W92_HIT_BOX_WORD_B_8042B738: usize = 0x8042_B738;

/// `0x802EE868` - descriptor passed beside the `+0xAC` position to both hit
/// tests of [`cull_check`]. `// unknown:` a render/collision description.
pub(crate) const W92_HIT_DESC_802EE868: usize = 0x802E_E868;

/// `0x800B56E0` - first hit test of [`cull_check`]
/// `(position, descriptor, box, owner_index)`.
pub(crate) const W92_HIT_TEST_800B56E0: usize = 0x800B_56E0;

/// `0x80064DA0` - second hit test of [`cull_check`], same four arguments but
/// keyed on the actor instead of the bare position.
pub(crate) const W92_HIT_VERIFY_80064DA0: usize = 0x8006_4DA0;

/// `0x8006D090` - binds an animation controller: `(controller, owner, desc a,
/// desc b, desc c)` in [`set_bc`].
pub(crate) const W92_ANIM_BIND_8006D090: usize = 0x8006_D090;

/// `0x802EE840`, `0x802EE84C`, `0x802EE858` - the three descriptors
/// [`set_bc`] hands to `0x8006D090`. `// unknown:` their contents.
pub(crate) const W92_ANIM_DESC_802EE840: usize = 0x802E_E840;
pub(crate) const W92_ANIM_DESC_802EE84C: usize = 0x802E_E84C;
pub(crate) const W92_ANIM_DESC_802EE858: usize = 0x802E_E858;

/// `0x8008F9F0` - effect spawner used by [`kill`]
/// `(name, 0, position, 0, 0)`; the same family as the `0x8008FB60` caller
/// [`da_pl_base_set_vs_pl_hip_attack_effect`] in this module.
pub(crate) const W92_EFFECT_SPAWN_8008F9F0: usize = 0x8008_F9F0;

/// `0x80306A08` - the string `"Wm_mr_fireball_hit"` that [`kill`]
/// spawns, read straight from the DOL string table.
pub(crate) const W92_HIT_EFFECT_NAME_80306A08: usize = 0x8030_6A08;

/// `0x80306C78` - the state-descriptor vtable installed at `+0x00` of each of
/// the four records [`sinit_d_a_fireball_base_cpp`] builds.
pub(crate) const W92_STATE_VTABLE_80306C78: u32 = 0x8030_6C78;

/// `0x80353F0C` - base of the four `0x40`-byte `daFireBall_Base_c` state
/// descriptors. The four records sit at `+0x00`, `+0x40`, `+0x80`, `+0xC0`.
pub(crate) const W92_STATE_DESC_80353F0C: usize = 0x8035_3F0C;

/// `0x80353F00` - the side table the four descriptors register against; one
/// entry per record, `0x40` apart.
pub(crate) const W92_STATE_LINK_80353F00: usize = 0x8035_3F00;

/// `0x80306B60` - base of the nine-word parameter blocks copied into the state
/// descriptors. Blocks follow each other every `0x24` bytes.
pub(crate) const W92_STATE_SOURCE_80306B60: usize = 0x8030_6B60;

/// `0x80306BF0` - `"daFireBall_Base_c::StateID_Move"` without its leading
/// byte; that leading byte is why the export prints the `+ 1`.
pub(crate) const W92_STATE_NAME_MOVE_80306BF0: usize = 0x8030_6BF0;

/// `0x80306C10`, `0x80306C30`, `0x80306C54` - the `Kill`, `EatIn` and `EatNo`
/// names. The last block is `0x24` after the second, not `0x20`.
pub(crate) const W92_STATE_NAME_KILL_80306C10: usize = 0x8030_6C10;
pub(crate) const W92_STATE_NAME_EAT_IN_80306C30: usize = 0x8030_6C30;
pub(crate) const W92_STATE_NAME_EAT_NO_80306C54: usize = 0x8030_6C54;

/// `0x8015F7C0` - stores the display name into a state descriptor:
/// `(descriptor, name)` in [`sinit_d_a_fireball_base_cpp`].
pub(crate) const W92_STATE_NAME_SETTER: usize = 0x8015_F7C0;

/// `0x802DC780` - registers a descriptor with its side table:
/// `(descriptor, destructor, side_table)`.
pub(crate) const W92_STATE_REGISTER_802DC780: usize = 0x802D_C780;

/// `0x800418C0` - the destructor [`sinit_d_a_fireball_base_cpp`] registers for every state
/// descriptor ([`state_virtual_id_destroy_800418c0`] in this module).
pub(crate) const W92_STATE_DESTRUCTOR_800418C0: usize = 0x8004_18C0;

/// `0x80040920..0x80040950` - the four twelve-byte getters that publish the
/// shared handler `0x80377A04` as the state object of each descriptor.
pub(crate) const W92_STATE_CREATOR_80040920: usize = 0x8004_0920;

/// Nine-element permutation applied to every parameter block by
/// [`sinit_d_a_fireball_base_cpp`]: destination word `k` takes source word
/// `W92_STATE_PERMUTATION[k]`. The compiler emitted three rotated groups of
/// three because the source block is copied in that order.
pub(crate) const W92_STATE_PERMUTATION: [usize; 9] = [6, 7, 8, 3, 4, 5, 0, 1, 2];

/// `0x8042B780` (`r2 - 0x7900`) - upper bound compared against the
/// sub-object's `+0xC8` by [`call_back_f_80042480`]. `// unknown:` the value.
pub(crate) const W92_REACHED_BOUND_8042B780: usize = 0x8042_B780;

/// `0x80377C48` - the game heap passed to the scratch-block initialiser in
/// [`create_mdl_80042650`] (the same heap [`W72_HEAP_FREE_80162920`] frees onto).
pub(crate) const W92_GAME_HEAP_80377C48: usize = 0x8037_7C48;

/// `0x800690C0` - zeroes a scratch block:
/// `(block, -1, heap, 0, size)`.
pub(crate) const W92_SCRATCH_INIT_800690C0: usize = 0x8006_90C0;

/// `0x800DF180` - looks a resource up in the file heap:
/// `(heap + 4, name, brres_name)`.
pub(crate) const W92_MODEL_LOOKUP_800DF180: usize = 0x800D_F180;

/// `0x8042A038` (`r13 - 0x5648`) - word whose `+4` is the file-heap handle
/// handed to `0x800DF180`. `// inferred:` a resource-manager pointer.
pub(crate) const W92_FILE_HEAP_8042A038: usize = 0x8042_A038;

/// `0x80306F68` - `"lift_ice_ashiba"`.
pub(crate) const W92_LIFT_NAME_80306F68: usize = 0x8030_6F68;

/// `0x80306F4C` - `"g3d_lift_ice_ashiba.brres"`.
pub(crate) const W92_LIFT_BRRES_80306F4C: usize = 0x8030_6F4C;

/// `0x80239E30` - resolves a named animation inside a model:
/// `(model_slot, name)`.
pub(crate) const W92_ANIM_RESOLVE_80239E30: usize = 0x8023_9E30;

/// `0x8016A3A0` - builds a render node from an animation:
/// `(node, anim, scratch, 0x20, 1, 0)`.
pub(crate) const W92_MODEL_BUILD_8016A3A0: usize = 0x8016_A3A0;

/// `0x8016A8E0` - flushes the scratch block after a build. Both callers in
/// this bucket reach it through a six-byte `b` thunk.
pub(crate) const W92_MODEL_FLUSH_8016A8E0: usize = 0x8016_A8E0;

/// `0x8042B7AC` (`r2 - 0x78D4`) - word stored in all three components by
/// [`ride_lift_init_set`]. `// unknown:` the value; it is not the `0x8042B878` zero
/// float.
pub(crate) const W92_ZERO_WORD_8042B7AC: usize = 0x8042_B7AC;

/// `0x800665D0` - `(source, 0) -> f64`, the current angle read by
/// [`ride_lift_init_set`].
pub(crate) const W92_ANGLE_QUERY_800665D0: usize = 0x8006_65D0;

/// `0x80429D40` (`r13 - 0x5940`) - first argument of `0x800665D0`.
/// `// inferred:` the angle source object.
pub(crate) const W92_ANGLE_SOURCE_80429D40: usize = 0x8042_9D40;

/// `0x8016A960` - opens the `+0x3A8` scene block:
/// `(block, 0x2000, arena, arena_end, 0x20, 0)`.
pub(crate) const W92_SCENE_OPEN_8016A960: usize = 0x8016_A960;

/// `0x8016A9B0` - closes the same block.
pub(crate) const W92_SCENE_CLOSE_8016A9B0: usize = 0x8016_A9B0;

/// `0x8042AE10` (`r13 - 0x4870`) - arena descriptor handed to
/// `0x8016A960`. `// unknown:` the contents.
pub(crate) const W92_SCRATCH_8042AE10: usize = 0x8042_AE10;

/// `0x804278E8` (`r13 - 0x7D98`) - second arena descriptor.
/// `// unknown:` the contents.
pub(crate) const W92_SCRATCH_END_804278E8: usize = 0x8042_78E8;

/// `0x80429E10` (`r13 - 0x5870`) - allocator state read by
/// [`create_mdl_80044460`]. `// inferred:` a streaming buffer pool.
pub(crate) const W92_STREAM_80429E10: usize = 0x8042_9E10;

/// `0x80087CA0` - size getter of that pool.
pub(crate) const W92_BUFFER_SIZE_80087CA0: usize = 0x8008_7CA0;

/// `0x80087CF0` - `(pool, buffer)` setter of that pool.
pub(crate) const W92_BUFFER_SET_80087CF0: usize = 0x8008_7CF0;

/// `0x802B9260` - allocator `(size, align)`.
pub(crate) const W92_ALLOC_802B9260: usize = 0x802B_9260;

/// `0x8000E840` - descriptor copy `(dst, src, 0x80, -1, scene)`.
pub(crate) const W92_BUFFER_COPY_8000E840: usize = 0x8000_E840;

/// `0x8010A2C0` - fills a four-byte id from the first model table.
/// `// unknown:` the table.
pub(crate) const W92_ID_FIRST_8010A2C0: usize = 0x8010_A2C0;

/// `0x8010A350` - fills a four-byte id from the second model table.
/// `// unknown:` the table.
pub(crate) const W92_ID_SECOND_8010A350: usize = 0x8010_A350;

/// `0x8042B818` (`r2 - 0x7868`) - the `2^52` bias of the unsigned-int to
/// double conversion in [`hash_eb707_ab1_4_edc9_e62`]. Read as `f64`.
pub(crate) const W92_UNSIGNED_BIAS_8042B818: usize = 0x8042_B818;

/// `0x8042B810` (`r2 - 0x7870`) - the scale added to and multiplied by the
/// low nibble in [`hash_eb707_ab1_4_edc9_e62`]. `// unknown:` the value.
pub(crate) const W92_NIBBLE_SCALE_8042B810: usize = 0x8042_B810;

/// `0x80045A10` - the seven-argument builder [`hash_eb707_ab1_4_edc9_e62`] tail-calls:
/// `(value: f64, index: f64, this, a, 0, c, d)`.
pub(crate) const W92_FIREBALL_BUILD_80045A10: usize = 0x8004_5A10;

/// `0x80307A4C` - `"obj_dokan"`.
pub(crate) const W92_DOKAN_NAME_80307A4C: usize = 0x8030_7A4C;

/// `0x80307A38` - `"g3d_obj_dokan.brres"`.
pub(crate) const W92_DOKAN_BRRES_80307A38: usize = 0x8030_7A38;

/// `0x80307A58` - `"obj_dokan_A"`.
pub(crate) const W92_DOKAN_A_80307A58: usize = 0x8030_7A58;

/// `0x80307A64` - `"obj_dokan_B"`.
pub(crate) const W92_DOKAN_B_80307A64: usize = 0x8030_7A64;

/// `0x80169D90` - binds a shape node: `(node, anim, scratch, 0x227, 1, 0)`.
pub(crate) const W92_SHAPE_BIND_80169D90: usize = 0x8016_9D90;

/// `0x80064BF0` - finishes a shape node.
pub(crate) const W92_SHAPE_COMMIT_80064BF0: usize = 0x8006_4BF0;

/// `0x8023A200` - looks an animation up in the first model half and returns
/// the eight-byte handle.
pub(crate) const W92_HANDLE_LOOKUP_8023A200: usize = 0x8023_A200;

/// `0x8023A270` - the same lookup in the second model half.
pub(crate) const W92_HANDLE_LOOKUP_8023A270: usize = 0x8023_A270;

/// `0x80166830` - builds a shape primitive: `(prim, a, b, scratch, 0, 1)`.
pub(crate) const W92_PRIM_BIND_80166830: usize = 0x8016_6830;

/// `0x80166BD0` - binds the primitive to its node.
pub(crate) const W92_PRIM_SET_80166BD0: usize = 0x8016_6BD0;

/// `0x80166EF0` - attaches the primitive to the material: `(f64, node, 0)`.
pub(crate) const W92_PRIM_ATTACH_80166EF0: usize = 0x8016_6EF0;

/// `0x80167420` - builds a polygon primitive.
pub(crate) const W92_POLY_BIND_80167420: usize = 0x8016_7420;

/// `0x80167800` - binds the polygon to its node.
pub(crate) const W92_POLY_SET_80167800: usize = 0x8016_7800;

/// `0x80167B20` - attaches the polygon to the material.
pub(crate) const W92_POLY_ATTACH_80167B20: usize = 0x8016_7B20;

/// `0x8042B820` (`r2 - 0x7860`) - multiplier from `+0x5C8` to the `+0xE0`
/// speed in [`calc_scale`]. `// unknown:` the value.
pub(crate) const W92_SPEED_SCALE_8042B820: usize = 0x8042_B820;

/// `0x8007FDA0` - releases the `+0x4E4` animation track.
pub(crate) const W92_TRACK_RELEASE_8007FDA0: usize = 0x8007_FDA0;

/// `0x8042B828` (`r2 - 0x7858`) - bias added to the speed before the track is
/// retimed in [`calc_down_length`]. `// unknown:` the value.
pub(crate) const W92_SPEED_BIAS_8042B828: usize = 0x8042_B828;

/// `0x8007FD10` - retimes the `+0x4E4` track to `(speed + bias)`.
pub(crate) const W92_TRACK_RETIME_8007FD10: usize = 0x8007_FD10;

// The constructor/destructor constants of `0x800460D0..0x80046FC0`.

/// `0x803084C8` - the actor class vtable stored at `+0x60` by the constructor
/// and restored by the destructor. `// unknown:` its contents.
pub(crate) const W92_ACTOR_VTABLE_803084C8: u32 = 0x8030_84C8;

/// `0x80308A80` - vtable of the member at `+0x494`.
pub(crate) const W92_MEMBER_VTABLE_80308A80: u32 = 0x8030_8A80;

/// `0x80329958` - vtable of the seven repeated sub-records at `+0x5B0`,
/// `+0x6F8`, `+0x820`, `+0x948`, `+0xA70`, `+0xB98` and `+0xCC0`.
pub(crate) const W92_MEMBER_VTABLE_80329958: u32 = 0x8032_9958;

/// `0x802D7AA0` - constructs one of those sub-records: `(record)`.
pub(crate) const W92_MEMBER_CTOR_802D7AA0: usize = 0x802D_7AA0;

/// `0x80064110` - base-class constructor of the actor.
pub(crate) const W92_BASE_CTOR_80064110: usize = 0x8006_4110;

/// `0x80197300` - initialises the effect record at `+0xDEC`:
/// `(record, 0, table + 0x5BC)`.
pub(crate) const W92_EFFECT_INIT_80197300: usize = 0x8019_7300;

/// `0x8042A488` (`r13 - 0x51F8`) - table whose `+0x5BC` is the third argument
/// of `0x80197300`. `// unknown:` the table.
pub(crate) const W92_EFFECT_TABLE_8042A488: usize = 0x8042_A488;

/// `0x80308A40` - vtable installed on the `+0xDEC` effect record.
pub(crate) const W92_EFFECT_VTABLE_80308A40: u32 = 0x8030_8A40;

/// `0x803089C0` - second vtable installed on the same record after the timer
/// registration.
pub(crate) const W92_EFFECT_VTABLE_803089C0: u32 = 0x8030_89C0;

/// `0x802DC9A0` - registers a periodic timer:
/// `(record, callback, destructor, 8, 6)`.
pub(crate) const W92_TIMER_REGISTER_802DC9A0: usize = 0x802D_C9A0;

/// `0x80275570` - initialises the four-slot sub-record at `+0xDEC`:
/// `(record, 0, 4)`.
pub(crate) const W92_SUBRECORD_INIT_80275570: usize = 0x8027_5570;

/// `0x80308950` - first interface vtable at `+0x1418`/`+0x1464`.
pub(crate) const W92_INTERFACE_VTABLE_80308950: u32 = 0x8030_8950;

/// `0x80308920` - interface vtable the constructor keeps at `+0x1418`.
pub(crate) const W92_INTERFACE_VTABLE_80308920: u32 = 0x8030_8920;

/// `0x802FEAF8` - descriptor stored at `+0x141C`/`+0x1468`.
pub(crate) const W92_INTERFACE_DESC_802FEAF8: u32 = 0x802F_EAF8;

/// `0x80308980` - descriptor stored at `+0x1420`/`+0x146C`.
pub(crate) const W92_INTERFACE_DESC_80308980: u32 = 0x8030_8980;

/// `0x80308998` - descriptor stored at `+0x1424`/`+0x1470`.
pub(crate) const W92_INTERFACE_DESC_80308998: u32 = 0x8030_8998;

/// `0x8015FC90` - builds one interface at `(object, desc a, desc b, handler)`.
pub(crate) const W92_INTERFACE_BUILD_8015FC90: usize = 0x8015_FC90;

/// `0x8042A1C8` (`r13 - 0x54B8`) - global object whose `+0x120F` and `+0x1210`
/// bytes seed `+0x349` and `+0x38F`. `// inferred:` the local-player record.
pub(crate) const W92_LOCAL_PLAYER_8042A1C8: usize = 0x8042_A1C8;

/// `0x8035421C` - animation name passed to actor slot `+0x294` by the
/// constructor.
pub(crate) const W92_ANIM_NAME_8035421C: usize = 0x8035_421C;

/// `0x8008C200` - constructs one of the four `+0x1164` effect records.
pub(crate) const W92_EFFECT_RECORD_CTOR_8008C200: usize = 0x8008_C200;

/// `0x8008C260` - destroys one `+0x1164` effect record.
pub(crate) const W92_EFFECT_RECORD_DTOR_8008C260: usize = 0x8008_C260;

/// `0x802DCA98` - removes a timer: `(record, callback, 8, 6)`.
pub(crate) const W92_TIMER_REMOVE_802DCA98: usize = 0x802D_CA98;

/// `0x80046490` - the periodic timer's destructor callback ([`nm_snd_object_4_sound_handle_prm_dtor`]),
/// registered by the constructor through [`W92_TIMER_REGISTER_802DC9A0`].
pub(crate) const W92_DEALLOC_CALLBACK_80046490: u32 = 0x8004_6490;

/// `0x80197380` - destroys the `+0xDEC` effect record.
pub(crate) const W92_EFFECT_FREE_80197380: usize = 0x8019_7380;

/// `0x8016D4B0` - releases the interface stored in a `0xCC0`-style record.
pub(crate) const W92_SUBRECORD_RELEASE_8016D4B0: usize = 0x8016_D4B0;

/// `0x80064490` - the base-class frame hook the mode-2 handler calls last.
pub(crate) const W92_BASE_TICK_80064490: usize = 0x8006_4490;

/// `0x80070820` - animation-controller query `(controller, index) -> u32`.
pub(crate) const W92_ANIM_QUERY_80070820: usize = 0x8007_0820;

/// `0x8027A200` - called by [`nm_snd_object_4_sound_handle_prm_dtor`] before the release; its result is
/// discarded, so it is a flush/barrier. `// inferred:`
pub(crate) const W92_FLUSH_8027A200: usize = 0x8027_A200;

/// `0x80370E14` - double handed to the `+0x5C` slot in [`da_pl_base_initialize_state_fall`].
/// `// unknown:` the value; BSS, runtime-initialised.
pub(crate) const W92_SLOT56_DOUBLE_80370E14: usize = 0x8037_0E14;

/// `0x80370EC8` / `0x80370ECC` - the two doubles handed to the `+0x5C` slot
/// in [`da_pl_base_set_cancel_crouch`]. `// unknown:` the values.
pub(crate) const W92_SLOT5C_DOUBLE_A_80370EC8: usize = 0x8037_0EC8;
pub(crate) const W92_SLOT5C_DOUBLE_B_80370ECC: usize = 0x8037_0ECC;

/// `0x8042B8A4` (`r2 - 0x77DC`) - divisor in [`da_pl_base_initialize_state_fall`]. `// unknown:`
/// the value.
pub(crate) const W92_FRAME_STEP_8042B8A4: usize = 0x8042_B8A4;

/// `0x8042CA70` (`r2 - 0x6610`) - negated rate passed to slot `+0x8C` when the
/// `+0x10D4` bit `0x4000` is set. `// unknown:` the value.
pub(crate) const W92_BRAKE_RATE_8042CA70: usize = 0x8042_CA70;

/// `0x8042B8A8` (`r2 - 0x77D8`) - rate passed to slot `+0x8C` otherwise; the
/// same word wave 91 names `W91_LAND_SPEED_8042B8A8`. `// unknown:` the value.
pub(crate) const W92_IDLE_RATE_8042B8A8: usize = 0x8042_B8A8;

/// `0x8042B87C` (`r2 - 0x7804`) - word stored at `+0x3EC` by the constructor;
/// the same slot wave 91 names `W91_FALL_BIAS_8042B87C` (16.0f).
pub(crate) const W92_CTOR_WORD_8042B87C: usize = 0x8042_B87C;

// ---------------------------------------------------------------------------
// Wave-92 call helpers
//
// Three call shapes in this bucket return or take `f64` in `f1` and cannot go
// through `platform::call*`, which is integer-only.
// ---------------------------------------------------------------------------

/// Calls `0x80045A10`, the fireball builder:
/// `(value: f64, index: f64, this, a, 0, c, d)`.
///
/// # Safety
/// `0x80045A10` must still be the seven-argument builder; the object must be
/// live.
pub(crate) unsafe fn w92_call_fireball_build(
    value: f64,
    index: f64,
    this: usize,
    a: u32,
    c: u32,
    d: u32,
) {
    let function = crate::platform::guest_fn!(W92_FIREBALL_BUILD_80045A10, fn(f64, f64, u32, u32, u32, u32, u32));
    function(value, index, this as u32, a, 0, c, d);
}

/// Calls an `(f64, u32, u32)` entry point and discards the result.
///
/// # Safety
/// `addr` must be an entry point with that exact shape.
pub(crate) unsafe fn w92_call_f64_u32_u32(addr: usize, value: f64, a: u32, b: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f64, u32, u32) -> u32);
    function(value, a, b)
}

/// Calls an `(f64)` entry point on an interface object and discards the result.
///
/// # Safety
/// `addr` must be an entry point with that exact shape.
pub(crate) unsafe fn w92_call_f64(addr: usize, value: f64) {
    let function = crate::platform::guest_fn!(addr, fn(f64));
    function(value);
}

/// Calls a `(f64, f64, f64, u32, u32)` entry point and discards the result.
///
/// # Safety
/// `addr` must be an entry point with that exact shape; the last two
/// arguments are the object and the selector.
pub(crate) unsafe fn w92_call_f64_f64_f64(addr: usize, a: f64, b: f64, c: f64, object: u32, selector: u32) {
    let function = crate::platform::guest_fn!(addr, fn(f64, f64, f64, u32, u32));
    function(a, b, c, object, selector);
}

/// Reads an `f64` from a fixed SDA slot.
///
/// # Safety
/// `addr` must point at eight readable bytes holding a double.
pub(crate) unsafe fn w92_read_f64(addr: usize) -> f64 {
    let mut raw = crate::platform::GuestLocal::new( [0u32; 2]);
    platform::write_u32(raw.as_mut_ptr() as usize, platform::read_u32(addr));
    platform::write_u32(raw.as_mut_ptr() as usize + 4, ActUnkW92ReadF64AddrView::at(addr).unk_4());
    f64::from_bits(((raw[0] as u64) << 32) | raw[1] as u64)
}

// ---------------------------------------------------------------------------
// 0x800414E0 - install the four `daFireBall_Base_c` state descriptors
// ---------------------------------------------------------------------------

/// Builds the four `Move`/`Kill`/`EatIn`/`EatNo` state descriptors at
/// `0x80353F0C..0x8035400C` from four nine-word parameter blocks, and
/// registers each one with its side table.
///
/// Each descriptor receives the name, the nine parameter words, the shared
/// vtable `0x80306C78` at `+0x00` and the shared handler `0x80377A04` at
/// `+0x30`. The nine-word copy is permuted: the compiler emitted the source
/// block rotated by six words, reproduced here through
/// [`W92_STATE_PERMUTATION`].
///
/// # Original
/// - Ghidra: `FUN_800414E0` at `0x800414E0` (888 bytes)
/// - Symbol: `__sinit_\d_a_fireball_base_cpp`
/// - Evidence: `work/ghidra/main-gb/export/800414e0_FUN_800414e0.c`
///
/// # Arguments
/// None; all four records and all four source blocks are fixed addresses.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes all four `0x40`-byte records, calls the four name setters
/// `0x8015F7C0`, the four getters `0x80040920..0x80040950` and the four
/// registrations `0x802DC780`.
///
/// # Safety
/// The four descriptor records must be writable and the four source blocks
/// readable. This is the module's own BSS, so both hold once the actor class
/// is installed.
///
/// # Confidence
/// high - the four blocks are the same 40 instructions with different
/// addresses; only the leading `+ 1` on the `Move` name is irregular and it is
/// reproduced literally.
pub unsafe fn sinit_d_a_fireball_base_cpp() {
    let descriptors = [
        W92_STATE_DESC_80353F0C,
        W92_STATE_DESC_80353F0C + 0x40,
        W92_STATE_DESC_80353F0C + 0x80,
        W92_STATE_DESC_80353F0C + 0xC0,
    ];
    let names = [
        W92_STATE_NAME_MOVE_80306BF0,
        W92_STATE_NAME_KILL_80306C10,
        W92_STATE_NAME_EAT_IN_80306C30,
        W92_STATE_NAME_EAT_NO_80306C54,
    ];
    let mut index = 0;
    while index < 4 {
        let source = W92_STATE_SOURCE_80306B60 + index * 0x24;
        let descriptor = descriptors[index];

        // observed: the nine source words are read before anything is written.
        let mut words = [0u32; 9];
        let mut word = 0;
        while word < 9 {
            words[word] = platform::read_u32(source + word * 4);
            word += 1;
        }

        let state = call0_u32(W92_STATE_CREATOR_80040920 + index * 0x10);
        platform::call2(
            W92_STATE_NAME_SETTER,
            descriptor as u32,
            names[index] as u32,
        );
        let mut slot = 0;
        while slot < 9 {
            platform::write_u32(
                descriptor + 0x0C + slot * 4,
                words[W92_STATE_PERMUTATION[slot]],
            );
            slot += 1;
        }
        ActUnk8001d1d0Descriptor::at(descriptor as usize).set_unk_0(W92_STATE_VTABLE_80306C78);
        ActUnk8001d1d0Descriptor::at(descriptor as usize).set_unk_30(state);
        platform::call3(
            W92_STATE_REGISTER_802DC780,
            descriptor as u32,
            W92_STATE_DESTRUCTOR_800418C0 as u32,
            (W92_STATE_LINK_80353F00 + index * 0x40) as u32,
        );
        index += 1;
    }
}

/// Applies the row-7 effect band to every player named by a bit mask.
///
/// For each of the four low bits set in `players` the body reloads the effect
/// display object from [`OWNER_TABLE_8042A008`] and posts the `0x80318C78`
/// row-7 record: `d_quake_start_shock(object, player, 7, 2, 0, 0)`, where `bands = 2`
/// selects its `d_quake_shock_motor` writer and `tails = 0` arms neither countdown.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800439B0`.
/// - Extent: `0x800439B0..0x80043A24` (116 bytes, 29 words), ending at the
///   `blr` at `0x80043A20`; four zero words follow at
///   `0x80043A24..0x80043A30` and the next body starts at `0x80043A30`.
/// - Reach: three REL `bl` sites in `d_basesNP`, `0x806D0D38`, `0x806D3D80`
///   and `0x80757558`; no main-image branch and no data word.
/// - Observed: `9421FFE0 stwu r1,-0x20(r1)`; `mflr r0`; `stw r0,0x24(r1)`;
///   `stw r31,0x1C(r1)`; `li r31,1`; `stw r30,0x18(r1)`; `li r30,0`;
///   `stw r29,0x14(r1)`; `mr r29,r4`; `7FA0F839 and r0,r29,r31`;
///   `41820020 bc 12,2`; `lwz r3,r13,-22136`; `7FC40774 extsb r4,r30`;
///   `li r5,7`; `li r6,2`; `li r7,0`; `li r8,0`; `4809510D bl 0x800D8B00`;
///   `addi r30,r30,1`; `57FF0E3C rlwinm r31,r31,1,24,30`;
///   `2C1E0004 cmpi cr0,r30,4`; `4180FFD0 bc 12,0 -> 0x800439D4`; epilogue;
///   `4E800020 blr`.
/// - Polarity: `41820020` is `bc 12,2` (`bt cr0.eq`) - a clear mask bit skips
///   that player's effect call; `4180FFD0` is `bc 12,0` (`bt cr0.lt`) - the
///   loop continues while `slot < 4`.
/// - Decoder note: `57FF0E3C` is `rlwinm r31,r31,1,24,30`, i.e.
///   `(bit << 1) & 0xFE`, so only the four player bits are ever tested;
///   `extsb r4,r30` sign-extends the `0..3` slot into the player argument.
///   The call sets six argument registers (`r3..r8`); the crate's
///   [`crate::engine::display::d_quake_start_shock`] model carries five and does not
///   forward `r8`, so the literal register set is kept through
///   `platform::call6`.
///
/// # Arguments
/// * `players` - bit mask of player slots to affect (`bit 0` = player `0`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four effect-record writes through `0x800D8B00`.
///
/// # Safety
/// [`OWNER_TABLE_8042A008`] must hold a live effect display object whenever a
/// mask bit is set.
///
/// # Confidence
/// medium - the mask loop, the six arguments and the bit extraction are
/// literal; the row-7 record role is `// inferred:` from
/// [`crate::engine::display::d_quake_start_shock`].
pub unsafe fn start_quake_shock_for_masked_players_800439b0(_unused: u32, players: u32) {
    let mut bit = 1u32;
    let mut slot = 0i32;
    while slot < 4 {
        if players & bit != 0 {
            let owner = platform::read_u32(OWNER_TABLE_8042A008);
            platform::call6(
                0x800D_8B00,
                owner,
                slot as u8 as i8 as i32 as u32,
                7,
                2,
                0,
                0,
            );
        }
        slot += 1;
        bit = (bit << 1) & 0xFE;
    }
}

// ---------------------------------------------------------------------------
// 0x80044940 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// One of the thirty-nine identical twelve-byte getters in this bucket; the
/// three translated here are the first of each run and the last of one, so a
/// later bulk pass has an anchor body to copy.
///
/// # Original
/// - Ghidra: `FUN_80044940` at `0x80044940` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_NetWait<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80044940_FUN_80044940.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_net_wait_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x80045590 - unpack the two movement fields of the `+0x04` word
// ---------------------------------------------------------------------------

/// Splits the `+0x04` word into its low nibble and bits `4..5`, converts both
/// to numbers and tail-calls the seven-argument fireball builder `0x80045A10`.
///
/// The export performs the classic `0x43300000` unsigned-to-double trick; the
/// two reads below are the same conversion written as Rust `as f64`.
///
/// # Original
/// - Ghidra: `FUN_80045590` at `0x80045590` (108 bytes)
/// - Symbol: `hash_EB707AB1_4EDC9E62`
/// - Evidence: `work/ghidra/main-gb/export/80045590_FUN_80045590.c`
///
/// # Arguments
/// - `this`: record whose `+0x04` word is unpacked.
/// - `a`, `c`, `d`: forwarded unchanged to `0x80045A10`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Tail-calls `0x80045A10`; this function writes nothing itself.
///
/// # Safety
/// `this + 4` must be readable; `0x80045A10` must be the builder that expects
/// this seven-argument shape.
///
/// # Confidence
/// medium - the masks, the bias subtraction and the two conversions are
/// literal; the meaning of the two packed fields stays inferred.
pub unsafe fn hash_eb707_ab1_4_edc9_e62(this: usize, a: u32, c: u32, d: u32) {
    let bits = FBase::at(this).params();
    let bias = w92_read_f64(W92_UNSIGNED_BIAS_8042B818);
    let scale = read_f32(W92_NIBBLE_SCALE_8042B810);
    // observed: `(double)(n & 0xF) * scale + scale`.
    // observed: `0x43300000` above the field (`lfd`) minus the 2^52 double.
    let value = (((f64::from_bits(0x4330_0000_0000_0000 | (bits & 0xF) as u64)) - bias) as f32) * scale + scale;
    // observed: `(double)((n >> 4) & 3)`.
    let index = f64::from_bits(0x4330_0000_0000_0000 | ((bits >> 4) & 3) as u64) - bias;
    w92_call_fireball_build(value as f64, (index as f32) as f64, this, a, c, d);
}

// ---------------------------------------------------------------------------
// 0x80046490 - flush, then release the object
// ---------------------------------------------------------------------------

/// Flushes through `0x8027A200` and releases `this` when `destroy` is
/// positive; always returns `this`.
///
/// # Original
/// - Ghidra: `FUN_80046490` at `0x80046490` (88 bytes)
/// - Symbol: `NMSndObject<4>::SoundHandlePrm::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/80046490_FUN_80046490.c`
///
/// # Arguments
/// - `this`: object to release, or `0`.
/// - `destroy`: release only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8027A200()` on every non-null call and `0x802B9280(this)` when
/// `destroy > 0`.
///
/// # Safety
/// A non-null `this` must be a live object accepted by the deallocator.
///
/// # Confidence
/// medium - the guard, the comma expression and the free are literal; the
/// flush callee takes no printed argument, so it is called with none.
pub unsafe fn nm_snd_object_4_sound_handle_prm_dtor(this: usize, destroy: i32) -> usize {
    if this != 0 {
        platform::call0(W92_FLUSH_8027A200);
        if destroy > 0 {
            platform::call1(DEALLOC_802B9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80047270 / 0x80047380 / 0x8004D6F0 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// First member of the `0x80047270..0x80047380` run: eighteen byte-identical
/// twelve-byte getters. The last member of that run is [`const_s_state_id_if_base_id_wait_jump_s_state_id`].
///
/// # Original
/// - Ghidra: `FUN_80047270` at `0x80047270` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_None<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80047270_FUN_80047270.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_none_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Last member of the `0x80047270..0x80047380` run (see [`const_s_state_id_if_base_id_none_s_state_id`]); the
/// seventeen bodies in between are byte-identical and are left to a bulk pass.
///
/// # Original
/// - Ghidra: `FUN_80047380` at `0x80047380` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_WaitJump<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80047380_FUN_80047380.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_wait_jump_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D6F0 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// First member of the `0x8004D6F0..0x8004D810` run: nineteen byte-identical
/// twelve-byte getters, the last of which is `0x8004D810`.
///
/// # Original
/// - Ghidra: `FUN_8004D6F0` at `0x8004D6F0` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoNone<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d6f0_FUN_8004d6f0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_none_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ===========================================================================
// Wave 97 - the last untranslated functions of the `0x80040000` bucket: the
// thirty-five remaining shared-handler getters, the fireball/track builder
// `0x80045A10` and the two effect drivers `0x800410F0` / `0x80047F10`.
//
// The bucket held 49 untranslated functions when this pass started. Eleven are
// still untranslated on purpose (see `docs/COVERAGE_WAVE97_PLAYER.md`): the
// eight stubs that open with a `bl 0x802DCDxx` outlined prologue, and the three
// bodies `0x800441E0`, `0x80044550` and `0x80048630`, whose export is dominated
// by paired-single `GQR` quantisation or by an unresolved owner pointer.
//
// SDA bases are the module's usual `r2 = 0x80433080` and `r13 = 0x8042F680`.
// ===========================================================================

// ---------------------------------------------------------------------------
// Wave-97 constants
// ---------------------------------------------------------------------------

/// `0x80429D60` (`r13 - 0x5920`) - owner object passed to the `0x284`
/// descriptor binder in [`begin_yogan_splash`]. `// unknown:` the object.
pub(crate) const W97_EFFECT_OWNER_80429D60: usize = 0x8042_9D60;

/// `0x80429EE8` (`r13 - 0x5798`) - effect manager passed to
/// `0x800929F0` in [`begin_yogan_splash`]. `// inferred:` effect manager.
pub(crate) const W97_EFFECT_MANAGER_80429EE8: usize = 0x8042_9EE8;

/// `0x80429DD0` (`r13 - 0x58B0`) - third argument (the owner word) of the
/// two-coordinate sound call in [`begin_yogan_splash`]. `// unknown:` the value.
pub(crate) const W97_EFFECT_POS_80429DD0: usize = 0x8042_9DD0;

/// `0x8042B748` (`r2 - 0x7938`) - the word the export writes into six of the
/// seven record slots built by [`begin_yogan_splash`]. `// unknown:` the value.
pub(crate) const W97_EFFECT_SHARED_8042B748: usize = 0x8042_B748;

/// `0x8006A4B0` - copies two words from a position: `(dst, src)`.
pub(crate) const W97_POSITION_COPY_8006A4B0: usize = 0x8006_A4B0;

/// `0x80198C30` - binds an effect descriptor: `(owner, 0x284, block, 0)`.
pub(crate) const W97_DESCRIPTOR_BIND_80198C30: usize = 0x8019_8C30;

/// `0x800929F0` - posts one five-argument effect record:
/// `(manager, record, flags, -1, out)`.
pub(crate) const W97_EFFECT_POST_800929F0: usize = 0x8009_29F0;

/// `0x80078410` - the two-coordinate sound call
/// `(x: f64, y: f64, owner, 0x12)`.
pub(crate) const W97_EFFECT_SOUND_80078410: usize = 0x8007_8410;

/// `0x802EE948` - base of the twelve-byte track records indexed by
/// [`hash_efa42_b69_2145_e248`]: `+0x00` is added to the model angle, `+0x04` is the key
/// half-width, `+0x08` is the halfword copied to `+0x104`.
pub(crate) const W97_TRACK_TABLE_802EE948: usize = 0x802E_E948;

/// `0x8042B824` (`r2 - 0x785C`) - the word stored in `+0xDC`, `+0xE0` and
/// `+0xE4` by [`hash_efa42_b69_2145_e248`]. `// unknown:` the value.
pub(crate) const W97_FIREBALL_ZERO_8042B824: usize = 0x8042_B824;

/// `0x8042B82C` (`r2 - 0x7854`) - fourth double of the track key built by
/// [`hash_efa42_b69_2145_e248`]. `// unknown:` the value.
pub(crate) const W97_FIREBALL_RATE_8042B82C: usize = 0x8042_B82C;

/// `0x8007FA40` - the twelve-argument track key builder used by
/// [`hash_efa42_b69_2145_e248`]: `(a: f64, b: f64, c: f64, d: f64, track, owner, flag,
/// 0, 0, 3, 0, 0)`.
pub(crate) const W97_TRACK_KEY_8007FA40: usize = 0x8007_FA40;

/// `0x8007F900` - resets one track object: `(track)`.
pub(crate) const W97_TRACK_RESET_8007F900: usize = 0x8007_F900;

/// `0x80075CA0` - two-pointer terrain probe used by [`da_pl_base_check_stand_up_roof`]:
/// `(x: in/out f32, out: f32, owner byte, mode byte) -> success`.
/// `// inferred:` the two pointers are separate scalars, because the export
/// reads only the second one back.
pub(crate) const W97_PROBE_80075CA0: usize = 0x8007_5CA0;

/// `0x8042B8B0` (`r2 - 0x77D0`) - divisor applied to the two probe offsets of
/// [`da_pl_base_check_stand_up_roof`]. `// unknown:` the value.
pub(crate) const W97_PROBE_SCALE_8042B8B0: usize = 0x8042_B8B0;

// ---------------------------------------------------------------------------
// Wave-97 call helpers
// ---------------------------------------------------------------------------

/// Calls the twelve-argument track key builder `0x8007FA40` used by
/// [`hash_efa42_b69_2145_e248`]; the five trailing zero/three words are fixed by the
/// original call site.
///
/// # Safety
/// `addr` must be that entry point, the track at `track` must be live, and
/// `owner` must be a valid actor.
pub(crate) unsafe fn w97_call_track_key(
    addr: usize,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    track: u32,
    owner: u32,
    flag: u32,
) {
    let function = crate::platform::guest_fn!(addr, fn(f64, f64, f64, f64, u32, u32, u32, u32, u32, u32, u32, u32));
    function(a, b, c, d, track, owner, flag, 0, 0, 3, 0, 0);
}

/// Calls an `(f64, f64, u32, u32)` entry point and discards the result.
///
/// # Safety
/// `addr` must be that entry point; the last two arguments are an owner word
/// and a selector.
pub(crate) unsafe fn w97_call_f64_f64_u32_u32(addr: usize, a: f64, b: f64, c: u32, d: u32) {
    let function = crate::platform::guest_fn!(addr, fn(f64, f64, u32, u32));
    function(a, b, c, d);
}

// ---------------------------------------------------------------------------
// 0x80044950 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Second and last member of the `0x80044940..0x80044950` pair; see
/// [`const_s_state_id_if_base_id_net_wait_s_state_id`] for the family.
///
/// # Original
/// - Ghidra: `FUN_80044950` at `0x80044950` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_NetMove<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80044950_FUN_80044950.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_net_move_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x80045A10 - build the fireball's track key and model
// ---------------------------------------------------------------------------

/// Stores the speed at `+0x5C8`, clears `+0xDC..+0xE4`, copies the selected
/// twelve-byte record's `+0x08` halfword to `+0x104`, builds the `+0x4E4`
/// track key from the same record, stores the caller's word at `+0x5B0` and
/// runs the model builder and the speed derivation.
///
/// The export opens with a `GQR0` guard (the `(float)` conversion of the two
/// `f64` arguments) and closes with its mirror image; both are quantisation
/// bookkeeping and are not reproduced.
///
/// # Original
/// - Ghidra: `FUN_80045A10` at `0x80045A10` (244 bytes)
/// - Symbol: `hash_EFA42B69_2145E248`
/// - Evidence: `work/ghidra/main-gb/export/80045a10_FUN_80045a10.c`
///
/// # Arguments
/// - `value`: `f64` speed stored at `+0x5C8` and added to the SDA word
///   `0x8042B828` to place the key's second coordinate.
/// - `offset`: `f64` added to the record's first float for the model builder.
/// - `this`: the fireball/track owner.
/// - `index`: selects the twelve-byte record at `0x802EE948`.
/// - `enable`: when non-zero, sets `+0x5B4` to `1`.
/// - `word`: stored at `+0x5B0`.
/// - `tail`: forwarded as the key builder's seventh argument.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five stores on `this`, one twelve-argument key build, one track reset, the
/// model build [`create_mdl_80045710`] and the speed derivation [`calc_scale`].
///
/// # Safety
/// `this` must be a live object with a resettable track at `+0x4E4`, the
/// `0x802EE948` table must be readable for `index * 12 + 10` bytes, and the
/// SDA word at `0x8042B828` must hold a float.
///
/// # Confidence
/// medium - every store and call is literal; the record's three fields and the
/// key builder's twelve-argument shape are inferred from the offsets and from
/// the already-translated [`hash_eb707_ab1_4_edc9_e62`] caller.
pub unsafe fn hash_efa42_b69_2145_e248(
    value: f64,
    offset: f64,
    this: usize,
    index: u32,
    enable: u32,
    word: u32,
    tail: u32,
) {
    // observed: `index * 0xc` is applied to the table base before any read.
    let record = (index.wrapping_mul(0xC) as usize) + W97_TRACK_TABLE_802EE948;
    let zero = platform::read_u32(W97_FIREBALL_ZERO_8042B824);
    let base = read_f32(W92_SPEED_BIAS_8042B828);
    let rate = read_f32(W97_FIREBALL_RATE_8042B82C);
    let span = ActUnk8001d1d0Record::at(record as usize).unk_4();
    let shape = platform::read_u16(record as usize + ActUnk8001d1d0Record::OFFSET_UNK_8);

    PlUnk80045a10::at(this).set_unk_5c8(value as f32);
    DBaseActor::at(this as usize).scale().set_x(f32::from_bits(zero));
    DBaseActor::at(this as usize).scale().set_y(f32::from_bits(zero));
    DBaseActor::at(this as usize).scale().set_z(f32::from_bits(zero));
    DBaseActor::at(this as usize).angle().set_z((shape) as i16);

    w97_call_track_key(
        W97_TRACK_KEY_8007FA40,
        -(span as f64),
        ((base as f64 + value) as f32) as f64,
        span as f64,
        rate as f64,
        (this + 0x4E4) as u32,
        this as u32,
        tail,
    );

    PlUnk80045a10::at(this).set_unk_5b0(word);
    if enable != 0 {
        PlUnk80045a10::at(this).set_unk_5b4(1);
    }

    platform::call1(W97_TRACK_RESET_8007F900, (this + 0x4E4) as u32);
    create_mdl_80045710(
        ((ActUnk8001d1d0Record::at(record as usize).unk_0() as f64 + offset) as f32) as f64,
        this,
    );
    calc_scale(this);
}

// ---------------------------------------------------------------------------
// 0x80047280 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 2 of the eighteen-entry `0x80047270..0x80047380` run; see
/// [`const_s_state_id_if_base_id_none_s_state_id`] for the family.
///
/// # Original
/// - Ghidra: `FUN_80047280` at `0x80047280` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Walk<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80047280_FUN_80047280.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_walk_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x80047290 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 3 of the eighteen-entry `0x80047270..0x80047380` run.
///
/// # Original
/// - Ghidra: `FUN_80047290` at `0x80047290` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Jump<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80047290_FUN_80047290.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_jump_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x800472A0 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 4 of the eighteen-entry `0x80047270..0x80047380` run.
///
/// # Original
/// - Ghidra: `FUN_800472A0` at `0x800472A0` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_SitJump<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/800472a0_FUN_800472a0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_sit_jump_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x800472B0 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 5 of the eighteen-entry `0x80047270..0x80047380` run.
///
/// # Original
/// - Ghidra: `FUN_800472B0` at `0x800472B0` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Fall<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/800472b0_FUN_800472b0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_fall_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x800472C0 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 6 of the eighteen-entry `0x80047270..0x80047380` run.
///
/// # Original
/// - Ghidra: `FUN_800472C0` at `0x800472C0` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Land<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/800472c0_FUN_800472c0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_land_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x800472D0 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 7 of the eighteen-entry `0x80047270..0x80047380` run.
///
/// # Original
/// - Ghidra: `FUN_800472D0` at `0x800472D0` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Crouch<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/800472d0_FUN_800472d0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_crouch_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x800472E0 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 8 of the eighteen-entry `0x80047270..0x80047380` run.
///
/// # Original
/// - Ghidra: `FUN_800472E0` at `0x800472E0` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Slip<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/800472e0_FUN_800472e0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_slip_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x800472F0 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 9 of the eighteen-entry `0x80047270..0x80047380` run.
///
/// # Original
/// - Ghidra: `FUN_800472F0` at `0x800472F0` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Turn<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/800472f0_FUN_800472f0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_turn_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x80047300 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 10 of the eighteen-entry `0x80047270..0x80047380` run.
///
/// # Original
/// - Ghidra: `FUN_80047300` at `0x80047300` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_HipAttack<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80047300_FUN_80047300.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_hip_attack_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x80047310 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 11 of the eighteen-entry `0x80047270..0x80047380` run.
///
/// # Original
/// - Ghidra: `FUN_80047310` at `0x80047310` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Swim<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80047310_FUN_80047310.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_swim_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x80047320 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 12 of the eighteen-entry `0x80047270..0x80047380` run.
///
/// # Original
/// - Ghidra: `FUN_80047320` at `0x80047320` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_JumpDai<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80047320_FUN_80047320.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_jump_dai_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x80047330 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 13 of the eighteen-entry `0x80047270..0x80047380` run.
///
/// # Original
/// - Ghidra: `FUN_80047330` at `0x80047330` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_PlayerJumpDai<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80047330_FUN_80047330.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_player_jump_dai_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x80047340 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 14 of the eighteen-entry `0x80047270..0x80047380` run.
///
/// # Original
/// - Ghidra: `FUN_80047340` at `0x80047340` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Funsui<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80047340_FUN_80047340.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_funsui_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x80047350 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 15 of the eighteen-entry `0x80047270..0x80047380` run.
///
/// # Original
/// - Ghidra: `FUN_80047350` at `0x80047350` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Kani<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80047350_FUN_80047350.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_kani_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x80047360 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 16 of the eighteen-entry `0x80047270..0x80047380` run.
///
/// # Original
/// - Ghidra: `FUN_80047360` at `0x80047360` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Cloud<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80047360_FUN_80047360.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_cloud_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x80047370 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 17 of the eighteen-entry `0x80047270..0x80047380` run.
///
/// # Original
/// - Ghidra: `FUN_80047370` at `0x80047370` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_AnimePlay<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80047370_FUN_80047370.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_anime_play_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D700 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 2 of the nineteen-entry `0x8004D6F0..0x8004D810` run; see
/// [`const_s_state_id_if_base_id_demo_none_s_state_id`] for the family.
///
/// # Original
/// - Ghidra: `FUN_8004D700` at `0x8004D700` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoStartWait<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d700_FUN_8004d700.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_start_wait_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D710 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 3 of the nineteen-entry `0x8004D6F0..0x8004D810` run.
///
/// # Original
/// - Ghidra: `FUN_8004D710` at `0x8004D710` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoWait<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d710_FUN_8004d710.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_wait_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D720 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 4 of the nineteen-entry `0x8004D6F0..0x8004D810` run.
///
/// # Original
/// - Ghidra: `FUN_8004D720` at `0x8004D720` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoInDokanU<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d720_FUN_8004d720.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_in_dokan_u_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D730 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 5 of the nineteen-entry `0x8004D6F0..0x8004D810` run.
///
/// # Original
/// - Ghidra: `FUN_8004D730` at `0x8004D730` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoInDokanD<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d730_FUN_8004d730.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_in_dokan_d_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D740 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 6 of the nineteen-entry `0x8004D6F0..0x8004D810` run.
///
/// # Original
/// - Ghidra: `FUN_8004D740` at `0x8004D740` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoInDokanR<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d740_FUN_8004d740.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_in_dokan_r_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D750 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 7 of the nineteen-entry `0x8004D6F0..0x8004D810` run.
///
/// # Original
/// - Ghidra: `FUN_8004D750` at `0x8004D750` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoInDokanL<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d750_FUN_8004d750.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_in_dokan_l_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D760 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 8 of the nineteen-entry `0x8004D6F0..0x8004D810` run.
///
/// # Original
/// - Ghidra: `FUN_8004D760` at `0x8004D760` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoOutDokanU<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d760_FUN_8004d760.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_out_dokan_u_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D770 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 9 of the nineteen-entry `0x8004D6F0..0x8004D810` run.
///
/// # Original
/// - Ghidra: `FUN_8004D770` at `0x8004D770` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoOutDokanD<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d770_FUN_8004d770.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_out_dokan_d_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D780 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 10 of the nineteen-entry `0x8004D6F0..0x8004D810` run.
///
/// # Original
/// - Ghidra: `FUN_8004D780` at `0x8004D780` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoOutDokanR<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d780_FUN_8004d780.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_out_dokan_r_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D790 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 11 of the nineteen-entry `0x8004D6F0..0x8004D810` run.
///
/// # Original
/// - Ghidra: `FUN_8004D790` at `0x8004D790` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoOutDokanL<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d790_FUN_8004d790.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_out_dokan_l_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D7A0 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 12 of the nineteen-entry `0x8004D6F0..0x8004D810` run.
///
/// # Original
/// - Ghidra: `FUN_8004D7A0` at `0x8004D7A0` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoOutDokanRoll<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d7a0_FUN_8004d7a0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_out_dokan_roll_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D7B0 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 13 of the nineteen-entry `0x8004D6F0..0x8004D810` run.
///
/// # Original
/// - Ghidra: `FUN_8004D7B0` at `0x8004D7B0` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoInWaterTank<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d7b0_FUN_8004d7b0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_in_water_tank_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D7C0 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 14 of the nineteen-entry `0x8004D6F0..0x8004D810` run.
///
/// # Original
/// - Ghidra: `FUN_8004D7C0` at `0x8004D7C0` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoOutWaterTank<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d7c0_FUN_8004d7c0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_out_water_tank_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D7D0 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 15 of the nineteen-entry `0x8004D6F0..0x8004D810` run.
///
/// # Original
/// - Ghidra: `FUN_8004D7D0` at `0x8004D7D0` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoRailDokan<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d7d0_FUN_8004d7d0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_rail_dokan_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D7E0 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 16 of the nineteen-entry `0x8004D6F0..0x8004D810` run.
///
/// # Original
/// - Ghidra: `FUN_8004D7E0` at `0x8004D7E0` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoDown<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d7e0_FUN_8004d7e0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_down_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D7F0 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 17 of the nineteen-entry `0x8004D6F0..0x8004D810` run.
///
/// # Original
/// - Ghidra: `FUN_8004D7F0` at `0x8004D7F0` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoNextGotoBlock<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d7f0_FUN_8004d7f0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_next_goto_block_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D800 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Member 18 of the nineteen-entry `0x8004D6F0..0x8004D810` run.
///
/// # Original
/// - Ghidra: `FUN_8004D800` at `0x8004D800` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoGoal<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d800_FUN_8004d800.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_goal_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x8004D810 - publish the shared handler
// ---------------------------------------------------------------------------

/// Returns the shared handler descriptor `0x80377A04`.
///
/// Last member (19) of the nineteen-entry `0x8004D6F0..0x8004D810` run, and
/// the last body of the three shared-handler runs in this bucket.
///
/// # Original
/// - Ghidra: `FUN_8004D810` at `0x8004D810` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_DemoControl<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/8004d810_FUN_8004d810.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_demo_control_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ===========================================================================
// Wave-98 constants
//
// Same two SDA bases as the rest of the module: `r2 = 0x80433080` and
// `r13 = 0x8042F680`. Every float marked "image" was read from
// `work/dol/main.elf` at the cited address.
// ===========================================================================

/// `0x80429C94` (`r13 - 0x59EC`): the carry/throw manager published by
/// [`da_py_demo_mng_ctor`]; [`da_pl_base_check_side_view_lemit`] only tests its `+0x94` word.
pub(crate) const W98_CARRY_MANAGER_80429C94: usize = 0x8042_9C94;

/// `0x8042A208` (`r13 - 0x5478`): edge-mode word read by [`da_pl_base_check_side_view_lemit`]
/// (`0` = automatic edge clamping enabled) and by [`da_pl_base_check_disp_side_lemit`] (`1` = the
/// whole test is skipped). `// inferred:` role.
pub(crate) const W98_EDGE_MODE_8042A208: usize = 0x8042_A208;

/// `0x80429DD0` (`r13 - 0x58B0`): the large world object. It carries the
/// `+0x900C6` "automatic edge disabled" byte, the `+0x90079` camera-lock mode
/// byte, the `+0x8FE70` height limit, and the frame floats at `+0x3C`, `+0x40`,
/// `+0x44` and `+0x48`. `// inferred:` roles, from the four callers.
pub(crate) const W98_WORLD_80429DD0: usize = 0x8042_9DD0;

/// `0x80429F7C` (`r13 - 0x5704`): object whose `+0x68` word and `+0x64` byte
/// the fireworks state machine writes in [`da_py_demo_mng_execute_goal_castle`]. `// inferred:`
/// notice board, because the celebration object next to it owns the
/// `+0xB5..+0xB9` bytes.
pub(crate) const W98_NOTICE_80429F7C: usize = 0x8042_9F7C;

/// `0x8042A040` (`r13 - 0x5640`): first argument of `0x800E0380` in
/// [`da_py_demo_mng_execute_goal_castle`]. `// unknown:` cue owner.
pub(crate) const W98_CUE_OWNER_8042A040: usize = 0x8042_A040;

/// `0x8042A1F0` (`r13 - 0x5490`): celebration object; [`da_py_demo_mng_execute_goal_castle`] sets its
/// `+0xB9`, `+0xB8` and `+0xB5` bytes and reads `+0xB6`/`+0xB7`.
pub(crate) const W98_CELEBRATE_8042A1F0: usize = 0x8042_A1F0;

/// `0x8042A1FC` (`r13 - 0x5484`): scratch word that receives the sign bit of
/// `player+0x14` in [`da_py_demo_mng_execute_goal_castle`]. `// unknown:` consumer.
pub(crate) const W98_SIGN_8042A1FC: usize = 0x8042_A1FC;

/// `0x8042A028` (`r13 - 0x5658`): per-player owner array used by
/// [`da_pl_base_start_pattern_rumble`]; entry `i` is at `+4 + i*4` and points at a record whose
/// `+0x55` byte gates the call.
pub(crate) const W98_OWNER_ARRAY_8042A028: usize = 0x8042_A028;

/// `0x8042BA90` (`r2 - 0x75F0`): four-entry parameter table forwarded to
/// [`da_py_mng_create`] by [`hash_fadadb78_a7194865`]. Image: `0x19`, `0x1A`, `0.5f`, `3800.0f`.
pub(crate) const W98_SLOT_PARAM_8042BA90: usize = 0x8042_BA90;

/// `0x8042B9F0` (`r2 - 0x7690`, image `-0.01f`) and `0x8042B9E0`
/// (`r2 - 0x76A0`, image `+0.01f`): the two speed clamps used by
/// [`da_pl_base_calc_side_limit_mult_l`] and [`da_pl_base_calc_side_limit_mult_r`].
pub(crate) const W98_MIN_STEP_8042B9F0: f32 = -0.01;
pub(crate) const W98_MAX_STEP_8042B9E0: f32 = 0.01;

/// `0x8042B9E4` (`r2 - 0x769C`, image `128.0f`): the lift the terrain probe in
/// [`da_pl_base_check_sink_sand`] adds to the actor Y.
pub(crate) const W98_PROBE_LIFT_8042B9E4: f32 = 128.0;

/// `0x8042B9F4` (`r2 - 0x768C`, image `96.0f`) and `0x8042B9F8`
/// (`r2 - 0x7688`, image `192.0f`): the two ceiling offsets in
/// [`da_pl_base_check_disp_over`].
pub(crate) const W98_CEILING_96_8042B9F4: f32 = 96.0;
pub(crate) const W98_CEILING_192_8042B9F8: f32 = 192.0;

/// `0x8042B9BC` (`r2 - 0x76C4`, image `24.0f`): the drop subtracted from the
/// frame depth in [`da_pl_base_under_over_check`].
pub(crate) const W98_DEPTH_MARGIN_8042B9BC: f32 = 24.0;

/// `0x8042BA48` (`r2 - 0x7638`, image `-1.0f`), `0x8042BA4C`
/// (`r2 - 0x7634`, image `1.0f`) and `0x8042BA50` (`r2 - 0x7630`, image
/// `0.6f`): the three seed floats [`d_py_mdl_base_hio_ctor`] stores into a fresh object.
pub(crate) const W98_SEED_MINUS_ONE_8042BA48: f32 = -1.0;
pub(crate) const W98_SEED_ONE_8042BA4C: f32 = 1.0;
pub(crate) const W98_SEED_RATIO_8042BA50: f32 = 0.6;

/// `0x8042BA68` (`r2 - 0x7618`, image `0.0f`): the Z slot written by
/// [`da_py_mng_get_player_set_pos`].
pub(crate) const W98_PLACEMENT_Z_8042BA68: f32 = 0.0;

/// `0x802EF0B8`: the `0x10`/`0x20`-stride constant records copied by
/// [`d_py_model_hio_reset_param`].
pub(crate) const W98_RECORD_BASE_802EF0B8: usize = 0x802E_F0B8;

/// `0x802EF148`: the second `0x10`-stride block copied by [`d_py_model_hio_reset_param`] into
/// `+0xD..+0x10`.
pub(crate) const W98_RECORD_TAIL_802EF148: usize = 0x802E_F148;

/// `0x802EF0E8`: the `0x20`-stride block copied by [`d_py_model_hio_reset_param`] into
/// `+0x05..+0x0C`.
pub(crate) const W98_RECORD_WIDE_802EF0E8: usize = 0x802E_F0E8;

/// `0x80429CC4` (`r13 - 0x59BC`): one-word slot state written by
/// [`set_slot_present_and_handle_8005f570`] with the caller's handle. `// unknown:` consumer.
pub(crate) const W98_HANDLE_WORD_80429CC4: usize = 0x8042_9CC4;

/// `0x802EF188` / `0x802EF18C` / `0x802EF190`: three parallel `0xC`-stride
/// tables of X/Y/Z nudges indexed by `record[0xB]` in [`da_py_mng_get_player_set_pos`].
pub(crate) const W98_NUDGE_X_802EF188: usize = 0x802E_F188;
pub(crate) const W98_NUDGE_Y_802EF18C: usize = 0x802E_F18C;
pub(crate) const W98_NUDGE_Z_802EF190: usize = 0x802E_F190;

/// `0x80354C30`: two `0xF0`-byte records copied whole by [`d_ac_py_hio_speed_init`].
pub(crate) const W98_FRAME_RECORDS_80354C30: usize = 0x8035_4C30;

/// `0x8030962C`: per-count pointer table (`count - 1` selects the record) whose
/// entries hold `0xC`-byte X/Y float pairs, used by [`da_py_demo_mng_set_hanabi_effect`].
pub(crate) const W98_FIREWORK_POS_8030962C: usize = 0x8030_962C;

/// `0x803096A0` / `0x803096F0`: the model-name pointer tables
/// `Wm_ob_fireworks_{y,b,g,p}` and `Wm_ob_fireworks_{1up,k}`.
pub(crate) const W98_FIREWORK_NAMES_803096A0: usize = 0x8030_96A0;
pub(crate) const W98_FIREWORK_1UP_803096F0: usize = 0x8030_96F0;

/// `0x80315B98` (mode), `0x80315B9C` (high) and `0x80315B9D` (low): the
/// three-byte "bonus stage" coordinate tested by [`da_py_demo_mng_execute_goal_castle`].
pub(crate) const W98_BONUS_MODE_80315B98: usize = 0x8031_5B98;
pub(crate) const W98_BONUS_HIGH_80315B9C: usize = 0x8031_5B9C;
pub(crate) const W98_BONUS_LOW_80315B9D: usize = 0x8031_5B9D;

// ---------------------------------------------------------------------------
// Wave-98 call helpers
//
// Three callees in this bucket take or return `f64` in `f1`, which
// `platform::call*` cannot express.
// ---------------------------------------------------------------------------

/// Calls `(f64, u32) -> f64`; `0x80082240` is the edge-margin query.
///
/// # Safety
/// `addr` must be an entry point with that exact shape and `owner` live.
pub(crate) unsafe fn w98_call_f64_owner(addr: usize, value: f64, owner: u32) -> f64 {
    let function = crate::platform::guest_fn!(addr, fn(f64, u32) -> f64);
    function(value, owner)
}

/// Calls `(u32) -> f64`; `0x80078A70` / `0x80078C10` are the two edge queries.
///
/// # Safety
/// `addr` must be an entry point with that exact shape and `owner` live.
pub(crate) unsafe fn w98_call_owner_f64(addr: usize, owner: u32) -> f64 {
    let function = crate::platform::guest_fn!(addr, fn(u32) -> f64);
    function(owner)
}

/// Calls `(f64, u32)` and discards the result; `0x80055900` installs a heading.
///
/// # Safety
/// `addr` must be an entry point with that exact shape and `this` live.
pub(crate) unsafe fn w98_call_f64_void(addr: usize, value: f64, this: u32) {
    let function = crate::platform::guest_fn!(addr, fn(f64, u32));
    function(value, this);
}

// ---------------------------------------------------------------------------
// 0x80055D00 - latch both edge flags without pushing
// ---------------------------------------------------------------------------

/// Silent twin of [`da_pl_base_check_disp_side_lemit`]: when the world's `+0x900C6` auto-edge byte
/// is clear, computes the same two bounds and only records that the actor has
/// left them, without calling either clamp.
///
/// # Original
/// - Ghidra: `FUN_80055D00` at `0x80055D00` (164 bytes)
/// - Symbol: `hash_3BBE9A98_F6CD625C`
/// - Evidence: `work/ghidra/main-gb/export/80055d00_FUN_80055d00.c`
///
/// # Arguments
/// - `player`: gameplay actor, same fields as [`da_pl_base_check_disp_side_lemit`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x140D`/`+0x1414` and/or `+0x140C`/`+0x1410`.
///
/// # Safety
/// The world object at [`W98_WORLD_80429DD0`] and the scene at
/// [`W22_SCENE_80429E00`] must be readable.
///
/// # Confidence
/// medium - the two conditions are literal; the roles of the four latched
/// fields are taken from [`da_pl_base_check_disp_side_lemit`].
pub unsafe fn hash_3_bbe9_a98_f6_cd625_c(player: usize) {
    let world = platform::read_u32(W98_WORLD_80429DD0) as usize;
    if DBg::at(world).auto_scroll_active() != 0 {
        return;
    }

    let scene = platform::read_u32(W22_SCENE_80429E00) as usize;
    let x = DBaseActor::at(player as usize).pos().x();
    let own = DaPlBase::at(player as usize).unk_3ec() as f64;
    let base = w98_call_f64_owner(0x8008_2240, x as f64, scene as u32);
    let left = (base + own) as f32;
    let inner = ((base + DBgParameter::at(scene).width() as f64) as f32 as f64 - own) as f32;
    let right = ACTOR_ONE + inner;

    if x >= left {
        DaPlBase::at(player as usize).set_unk_140d(1);
        DaPlBase::at(player as usize).set_unk_1414(x - left);
    }
    if x <= right {
        DaPlBase::at(player as usize).set_unk_140c(1);
        DaPlBase::at(player as usize).set_unk_1410(DBaseActor::at(player as usize).prev_pos().x() - right);
    }
}

// ---------------------------------------------------------------------------
// 0x8005F4D0 - hand a free slot to the spawn helper
// ---------------------------------------------------------------------------

/// Scans the four slots for a free one; on the first free slot it marks it with
/// [`set_slot_present_and_handle_8005f570`], inserts the caller's object through [`da_py_mng_create`] using
/// the parameter word for `selector`, and reports success.
///
/// # Original
/// - Ghidra: `FUN_8005F4D0` at `0x8005F4D0` (156 bytes)
/// - Symbol: `hash_FADADB78_A7194865`
/// - Evidence: `work/ghidra/main-gb/export/8005f4d0_FUN_8005f4d0.c`
///
/// # Arguments
/// - `object`: word forwarded to [`da_py_mng_create`] as its second argument.
/// - `handle`: word stored by [`set_slot_present_and_handle_8005f570`].
/// - `selector`: index into the four-word table at
///   [`W98_SLOT_PARAM_8042BA90`].
///
/// # Returns
/// `1` when a slot was taken, `0` when all four are busy.
///
/// # Side effects
/// One or two slot writes and two calls; nothing when no slot is free.
///
/// # Safety
/// The slot tables must be live and `selector < 4`.
///
/// # Confidence
/// high - the loop bound, the free test and the two calls are literal.
pub unsafe fn hash_fadadb78_a7194865(object: u32, handle: u32, selector: u32) -> u32 {
    let mut slot = 0usize;
    while slot < 4 {
        if da_py_mng_get_player(slot) == 0 {
            set_slot_present_and_handle_8005f570(handle, slot as u32);
            da_py_mng_create(
                slot as u32,
                object,
                platform::read_u32(W98_SLOT_PARAM_8042BA90 + selector as usize * 4),
                0,
            );
            return 1;
        }
        slot += 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x8005F570 - mark a slot reserved for a character
// ---------------------------------------------------------------------------

/// Sets the slot's presence bit in [`SDA_SLOT_MASK_80429CA8`], stores handle
/// `1` in the slot table, raises flag `8` on the slot's character, and records
/// the caller's handle word in SDA.
///
/// # Original
/// - Ghidra: `FUN_8005F570` at `0x8005F570` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8005f570_FUN_8005f570.c`
///
/// # Arguments
/// - `handle`: word written to [`W98_HANDLE_WORD_80429CC4`].
/// - `slot`: `0..=3`; its character id is read from
///   [`W88_SLOT_CHAR_ID_80354E60`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four writes: the presence byte, the handle table, the per-character flags and
/// the SDA handle word.
///
/// # Safety
/// `slot < 4` and the character id must index the four-entry flag table.
///
/// # Confidence
/// high - the four stores and the `8` flag are literal; only the flag's meaning
/// is inferred.
pub unsafe fn set_slot_present_and_handle_8005f570(handle: u32, slot: u32) {
    let character = platform::read_u32(W88_SLOT_CHAR_ID_80354E60 + slot as usize * 4);
    // `slw` counts with six bits: 32..63 shift the bit out entirely.
    let mask = platform::read_u8(SDA_SLOT_MASK_80429CA8) | ((1u64 << ((slot & 0xFF) & 63)) as u8);
    platform::write_u8(SDA_SLOT_MASK_80429CA8, mask);
    platform::write_u32(W88_SLOT_HANDLES_80354E50 + slot as usize * 4, 1);
    platform::write_u32(W88_CHAR_FLAGS_80354E80 + character as usize * 4, 8);
    platform::write_u32(W98_HANDLE_WORD_80429CC4, handle);
}

// ===========================================================================
// Wave 103: the remaining `0x80050000` bucket leaves.
//
// Three groups, all on the same gameplay player actor:
//
// * the per-frame motion integrator (`0x80054F80`, `0x80055330`, `0x80055900`,
//   `0x80055FF0`, `0x80056E40`, `0x800571C0`, `0x800573F0`) - velocity, ground
//   and edge probes, and the two rotated-offset builders;
// * the effect-slot inserter pair `0x80058B20` / `0x80058EE0`, which share the
//   `0x802DCD74` save-register prologue and the `+0x74` slot array;
// * the HUD/spawn bookkeeping leaves `0x8005BFD0..0x8005F5C0`.
//
// Start at [`da_pl_base_check_water`] for the ground probe or [`da_py_mng_update`] for the
// per-frame slot update.
// ===========================================================================

// ---------------------------------------------------------------------------
// Wave 103 shared constants
// ---------------------------------------------------------------------------

/// `f32` `-2.0` at `0x8042B8D8` (`r2 - 0x77A8`), the `+0xEC` value used when the
/// player is neither nearly stopped nor event-flagged in [`da_pl_base_post_bg_cross`].
pub(crate) const W103_NEG_TWO_8042B8D8: f32 = -2.0;

/// `f32` `-1.0` at `0x8042B8A8` (`r2 - 0x77D8`), the step applied when the
/// `+0x310` value is strictly inside the unit interval in [`da_pl_base_post_bg_cross`].
pub(crate) const W103_NEG_ONE_8042B8A8: f32 = -1.0;

/// `f32` `0.01` at `0x8042B9E0` (`r2 - 0x76A0`), the speed threshold that arms
/// the `+0x14C8` step in [`da_pl_base_post_bg_cross`].
pub(crate) const W103_CENTI_8042B9E0: f32 = 0.01;

/// `f32` `16.0` at `0x8042B87C` (`r2 - 0x7804`), the clearance used by the
/// vertical/horizontal band checks in [`da_pl_base_check_display_out_dead`].
pub(crate) const W103_SIXTEEN_8042B87C: f32 = 16.0;

/// `f32` `20.0` at `0x8042B958` (`r2 - 0x7728`), the default depth limit of
/// [`da_pl_base_check_display_out_dead`].
pub(crate) const W103_TWENTY_8042B958: f32 = 20.0;

/// `f32` `64.0` at `0x8042B9FC` (`r2 - 0x7684`), the depth limit used in the
/// two special stage modes of [`da_pl_base_check_display_out_dead`].
pub(crate) const W103_SIXTY_FOUR_8042B9FC: f32 = 64.0;

/// `f32` `128.0` at `0x8042B9E4` (`r2 - 0x769C`), the high clearance of the
/// second band test in [`da_pl_base_check_display_out_dead`].
pub(crate) const W103_HUNDRED_TWENTY_EIGHT_8042B9E4: f32 = 128.0;

/// `f32` `-1420.0` at `0x8042BA00` (`r2 - 0x7680`), the floor of the
/// multi-hit acceptance window in [`da_pl_base_check_press_bg`].
pub(crate) const W103_NEG_1420_8042BA00: f32 = -1420.0;

/// `f32` `4096.0` at `0x8042B8B0` (`r2 - 0x77D0`), the scale of the `+0x10C0`
/// fixed-point word in [`da_pl_base_check_display_out_dead`] and [`da_pl_base_check_water`].
pub(crate) const W103_FIXED_4096_8042B8B0: f32 = 4096.0;

/// `f32` `0.00390625` (`1/256`) at `0x8042B8C0` (`r2 - 0x77C0`), the scale
/// between a 16-bit turn angle and the argument of the angular helpers
/// `0x80237BD0` / `0x80237C40`.
pub(crate) const W103_ANGLE_SCALE_8042B8C0: f32 = 0.00390625;

/// `f32` `-0.5` at `0x8042BA04` (`r2 - 0x767C`), the lower speed clamp of
/// [`da_pl_base_calc_player_speed_xy`].
pub(crate) const W103_NEG_HALF_8042BA04: f32 = -0.5;

/// `f32` `0.5` at `0x8042B8C4` (`r2 - 0x77BC`), the upper speed clamp of
/// [`da_pl_base_calc_player_speed_xy`] and the half-height scale in its ground probe.
pub(crate) const W103_HALF_8042B8C4: f32 = 0.5;

/// `f32` `1.8` at `0x8042BA08` (`r2 - 0x7678`), the step multiplier used when
/// the current `+0x10C` is not larger than the clamped speed limit.
pub(crate) const W103_ONE_POINT_EIGHT_8042BA08: f32 = 1.8;

/// `f32` `5.0` at `0x8042B900` (`r2 - 0x7780`), the default half-width of the
/// `+0xE8` velocity clamp in [`da_pl_base_calc_player_speed_xy`].
pub(crate) const W103_FIVE_8042B900: f32 = 5.0;

/// `f32` `2.5` / `-2.5` at `0x8042B8CC` / `0x8042BA0C` (`r2 - 0x77B4` /
/// `r2 - 0x7674`), the absolute speed cap of [`da_pl_base_pos_move_angle_player`].
pub(crate) const W103_TWO_POINT_FIVE_8042B8CC: f32 = 2.5;
pub(crate) const W103_NEG_TWO_POINT_FIVE_8042BA0C: f32 = -2.5;

/// Four-entry `f32` table at `0x8042B840` (`r2 - 0x7840`) indexed by the facing
/// byte `+0x348`; `// observed:` `1.0`, `-1.0`, `3.628`, `3.5`.
pub(crate) const W103_FACE_SCALE_8042B840: usize = 0x8042_B840;

/// Five-entry `f32` animation-rate table at `0x802EEB8C` read by
/// [`da_pl_base_calc_player_speed_xy`]: `0.6`, `0.55`, `0.5`, `0.45`, `0.4`.
pub(crate) const W103_RATE_TABLE_802EEB8C: usize = 0x802E_EB8C;

/// `0x80070920` / `0x80070980` - the two 16-bit slope queries on the animation
/// controller at `+0x1EC`. `0x80070920` is translated in `game::stage` as the
/// half-turn variant; `0x80070980` is its sibling.
pub(crate) const W103_SLOPE_80070920: usize = 0x8007_0920;
pub(crate) const W103_SLOPE_ALT_80070980: usize = 0x8007_0980;

/// `0x80237BD0` (sine) and `0x80237C40` (cosine), the two `f64` angular helpers
/// this actor family shares. Their identity is `// inferred:` from the axes the
/// results feed, as recorded by the `game::bases` lane.
pub(crate) const W103_SIN_80237BD0: usize = 0x8023_7BD0;
pub(crate) const W103_COS_80237C40: usize = 0x8023_7C40;

/// `0x8006CD00` - publishes a rotated velocity vector for `(player, vector)`.
pub(crate) const W103_SET_VELOCITY_8006CD00: usize = 0x8006_CD00;

/// `0x80075FD0` - the six-argument ground/collision probe: two `f32` triples,
/// one out word, two mask bytes and a flag.
pub(crate) const W103_PROBE_80075FD0: usize = 0x8007_5FD0;

/// `0x80075270` - ground classifier used by [`da_pl_base_check_water`]; returns `0` (none),
/// `1` (ground), `2` (water) or a walkable-edge code.
pub(crate) const W103_GROUND_80075270: usize = 0x8007_5270;

/// `0x800752D0` - height of the last ground classification for a player.
pub(crate) const W103_GROUND_HEIGHT_800752D0: usize = 0x8007_52D0;

/// `0x80075750` / `0x80075780` - write the two position words and the halfword
/// recorded at `+0x114C..+0x1158` when the ground code is `2`.
pub(crate) const W103_GROUND_POINT_80075750: usize = 0x8007_5750;
pub(crate) const W103_GROUND_CODE_80075780: usize = 0x8007_5780;

/// `0x80076530` - the `(f64, f64, u8, u8, u32)` water-entry query of
/// [`da_pl_base_check_water`]; its result is stored at `+0x1140`.
pub(crate) const W103_WATER_80076530: usize = 0x8007_6530;

/// `0x8027B160` / `0x8027B1C0` - the two slot-attach calls used by
/// [`nm_snd_object_4_start_sound`] / [`nm_snd_object_4_hold_sound`] with `(owner, slot, key, 0)`.
pub(crate) const W103_SLOT_ATTACH_8027B160: usize = 0x8027_B160;
pub(crate) const W103_SLOT_ATTACH_8027B1C0: usize = 0x8027_B1C0;

/// `0x80196190` / `0x80197400` - the effect publish pair: `(dispatcher, slot,
/// cue)` and `(owner, slot, key, argument)`.
pub(crate) const W103_EFFECT_POST_80196190: usize = 0x8019_6190;
pub(crate) const W103_EFFECT_LINK_80197400: usize = 0x8019_7400;

/// BSS four-word list at `0x80354E30`: the ordered spawn slots published by
/// [`da_py_demo_mng_gen_course_in_list`] and consumed by the spawner.
pub(crate) const W103_SLOT_ORDER_80354E30: usize = 0x8035_4E30;

/// BSS four-word counters at `0x80354EB0` and the four flag words at
/// `0x80354EC0` cleared when a counter reaches zero. `// unknown:` what the
/// counters gate; they are only decremented in [`da_py_mng_update`].
pub(crate) const W103_COUNTDOWN_80354EB0: usize = 0x8035_4EB0;
pub(crate) const W103_COUNTDOWN_FLAG_80354EC0: usize = 0x8035_4EC0;

/// SDA words used only by the per-frame update [`da_py_mng_update`]:
/// `+0x56A8` = `0x80429FB8` (the task object passed to `0x800D0B20`),
/// `+0x5690` = `0x80429FD0` (the object passed to `0x800D2D80`),
/// `+0x5678` = `0x80429FE8` (input/button object whose `+0x30` word is read),
/// `+0x59A0` = `0x80429CE0` (one-shot latch),
/// `+0x59A4` = `0x80429CDC` (cached copy of the `0x80429CD8` mask).
pub(crate) const W103_TASK_80429FB8: usize = 0x8042_9FD8;
pub(crate) const W103_OBJECT_80429FD0: usize = 0x8042_9FF0;
pub(crate) const W103_INPUT_80429FE8: usize = 0x8042_A008;
pub(crate) const W103_LATCH_80429CE0: usize = 0x8042_9CE0;
pub(crate) const W103_CACHED_80429CDC: usize = 0x8042_9CDC;

/// `0x800608E0`, `0x80101960`, `0x80060200` and the `0x8015xxx` render-target
/// calls driven once per frame by [`da_py_mng_update`]. `// unknown:` exact roles.
pub(crate) const W103_FRAME_800608E0: usize = 0x8006_08E0;
pub(crate) const W103_TARGET_80101960: usize = 0x8010_1960;
pub(crate) const W103_TARGET_ID_80060200: usize = 0x8006_0200;
pub(crate) const W103_TARGET_SET_80159880: usize = 0x8015_9880;
pub(crate) const W103_TARGET_MODE_80159960: usize = 0x8015_9960;
pub(crate) const W103_TARGET_WORD_80159CB0: usize = 0x8015_9CB0;
pub(crate) const W103_TARGET_COMMIT_80159AF0: usize = 0x8015_9AF0;

/// `0x800D0B20` / `0x800D2D80` - the two tail toggles of [`da_py_mng_update`].
pub(crate) const W103_TOGGLE_800D0B20: usize = 0x800D_0B20;
pub(crate) const W103_TOGGLE_800D2D80: usize = 0x800D_2D80;

/// Calls the four-argument ground probe `0x80075FD0`.
///
/// # Safety
/// `addr` must be that entry point; both `f32` triples must be readable and the
/// out word writable.
pub(crate) unsafe fn w103_call_probe(
    addr: usize,
    a: usize,
    b: usize,
    out: usize,
    terrain: u32,
    flag: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(usize, usize, usize, u32, u32, u32) -> u32);
    function(a, b, out, terrain, flag, 0)
}

/// Calls the `(f64, f64, u32, u32, u32) -> u32` water query `0x80076530`.
///
/// # Safety
/// `addr` must be that entry point and the owner live.
pub(crate) unsafe fn w103_call_f64_f64_u32_u32_u32(
    addr: usize,
    a: f64,
    b: f64,
    c: u32,
    d: u32,
    e: u32,
) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f64, f64, u32, u32, u32) -> u32);
    function(a, b, c, d, e)
}

/// Calls one of the two angular helpers `0x80237BD0` / `0x80237C40`.
///
/// `angle_256` is already scaled by [`W103_ANGLE_SCALE_8042B8C0`], i.e. it is
/// the 1/256-turn argument the original builds from a 16-bit height angle.
///
/// # Safety
/// `addr` must be `0x80237BD0` or `0x80237C40`.
pub(crate) unsafe fn w103_sin_cos(addr: usize, angle_256: f32) -> f32 {
    w103_sin_cos_f1(addr, angle_256) as f32
}

/// `SinFIdx`/`CosFIdx` with the result as the guest leaves it in f1 (double
/// precision: callers that feed it to `fmuls` must not round it first).
pub(crate) unsafe fn w103_sin_cos_f1(addr: usize, angle_256: f32) -> f64 {
    // With guest memory, the guest function runs on the guest CPU (f1 in, f1
    // out); a host call to a guest address would crash.
    #[cfg(feature = "guest-memory")]
    {
        platform::call_registers(addr, &[], &[f64::from(angle_256)]).expect("SinFIdx/CosFIdx call").f1
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let function: extern "C" fn(f64) -> f64 = core::mem::transmute(addr);
        function(angle_256 as f64)
    }
}

// ---------------------------------------------------------------------------
// 0x80058B20 - insert an effect into the first free slot
// ---------------------------------------------------------------------------

/// Inserts one effect into the owner's `+0x74` slot array, replacing the first
/// free entry.
///
/// The array holds `count = owner[+0x54]` entries of `{object, weight}` with a
/// stride of eight bytes. A free entry is `+0x74 == 0`; the routine stamps
/// `1.0` into its `+0x78` weight word, attaches the new object through
/// `0x8027B160(owner, slot, key, 0)`, and only when the attach stored a
/// non-zero object does it post the cue and the link.
///
/// # Original
/// - Ghidra: `FUN_80058B20` at `0x80058B20` (236 bytes)
/// - Symbol: `NMSndObject<4>::startSound(unsigned long, const nw4r::math::VEC2&, unsigned long)`
/// - Evidence: `work/ghidra/main-gb/export/80058b20_FUN_80058b20.c`
///
/// # Arguments
/// - `key`: word the effect is keyed by (also its `+0x9C` identity, see
///   [`nm_snd_object_4_hold_sound`]).
/// - `owner`: holder of the count at `+0x54` and the slot array at `+0x74`.
/// - `cue`: sound/effect cue posted through `0x80196190`.
/// - `argument`: fourth word passed to `0x80197400`.
///
/// # Returns
/// Nothing; a full array is a silent no-op.
///
/// # Side effects
/// One `+0x78` weight write, one attach and at most one cue/link pair.
///
/// # Safety
/// `owner` must be live with a readable `+0x54` count and a writable slot array
/// of `count * 8` bytes at `+0x74`; the UI table at [`W18_UI_8042A488`] must be
/// readable.
///
/// # Confidence
/// medium - the search, the weight store and the three calls are literal; the
/// `+0x54`/`+0x74`/`+0x78` roles are inferred from the two inserters that share
/// them.
pub unsafe fn nm_snd_object_4_start_sound(key: u32, owner: usize, cue: u32, argument: u32) {
    let count = (NMSndObject::at(owner).unk_54()) as i32;
    let mut slot = 0usize;
    let mut index = 0i32;
    let mut remaining = count;
    while remaining != 0 {
        let base = owner + index as usize * 8;
        if NMSndObject::at(base).unk_74() == 0 {
            NMSndObject::at(base).set_unk_78(W87_ONE_8042B874.to_bits());
            slot = base + crate::game::layouts::NMSndObject::OFFSET_UNK_74;
            break;
        }
        index += 1;
        remaining -= 1;
    }

    if slot != 0 {
        platform::call4(
            W103_SLOT_ATTACH_8027B160,
            owner as u32,
            slot as u32,
            key,
            0,
        );
        if NMSndObject4Slot::at(slot as usize).unk_0() != 0 {
            platform::call3(
                W103_EFFECT_POST_80196190,
                platform::read_u32(W18_UI_8042A488),
                slot as u32,
                cue,
            );
            platform::call4(
                W103_EFFECT_LINK_80197400,
                owner as u32,
                slot as u32,
                key,
                argument,
            );
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80058EE0 - reuse or insert an effect slot keyed by identity
// ---------------------------------------------------------------------------

/// Reuses the slot whose object already carries `key` at `+0x9C`, otherwise
/// takes the first free slot exactly like [`nm_snd_object_4_start_sound`].
///
/// The difference from the sibling inserter is the attach entry point
/// `0x8027B1C0` (the "existing or create" variant) instead of `0x8027B160`;
/// the rest of the body - the search, the `1.0` weight, the cue (`0x80196190`)
/// and the link (`0x80197400`) - is identical.
///
/// # Original
/// - Ghidra: `FUN_80058EE0` at `0x80058EE0` (332 bytes)
/// - Symbol: `NMSndObject<4>::holdSound(unsigned long, const nw4r::math::VEC2&, unsigned long)`
/// - Evidence: `work/ghidra/main-gb/export/80058ee0_FUN_80058ee0.c`
///
/// # Arguments
/// Same as [`nm_snd_object_4_start_sound`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`nm_snd_object_4_start_sound`], with the extra read of the matched object's `+0x9C`.
///
/// # Safety
/// Same as [`nm_snd_object_4_start_sound`]; every non-zero slot object must expose a readable
/// `+0x9C` word.
///
/// # Confidence
/// medium - both loops and the swapped attach call are literal; the `+0x9C`
/// identity word is inferred from the comparison alone.
pub unsafe fn nm_snd_object_4_hold_sound(key: u32, owner: usize, cue: u32, argument: u32) {
    let count = (NMSndObject::at(owner).unk_54()) as i32;
    let mut slot = 0usize;

    let mut index = 0i32;
    let mut entry = owner;
    let mut remaining = count;
    while remaining != 0 {
        let object = NMSndObject::at(entry as usize).unk_74();
        if object != 0 && key == PlUnkSnd9c::at(object as usize).unk_9c() {
            slot = owner + index as usize * 8 + 0x74;
            break;
        }
        entry += 8;
        index += 1;
        remaining -= 1;
    }

    if slot == 0 {
        let mut index = 0i32;
        let mut entry = owner;
        let mut remaining = count;
        while remaining != 0 {
            if NMSndObject::at(entry as usize).unk_74() == 0 {
                let base = owner + index as usize * 8;
                NMSndObject::at(base).set_unk_78(W87_ONE_8042B874.to_bits());
                slot = base + crate::game::layouts::NMSndObject::OFFSET_UNK_74;
                break;
            }
            entry += 8;
            index += 1;
            remaining -= 1;
        }
    }

    if slot != 0 {
        platform::call4(
            W103_SLOT_ATTACH_8027B1C0,
            owner as u32,
            slot as u32,
            key,
            0,
        );
        if NMSndObject4Slot::at(slot as usize).unk_0() != 0 {
            platform::call3(
                W103_EFFECT_POST_80196190,
                platform::read_u32(W18_UI_8042A488),
                slot as u32,
                cue,
            );
            platform::call4(
                W103_EFFECT_LINK_80197400,
                owner as u32,
                slot as u32,
                key,
                argument,
            );
        }
    }
}

/// Resolves the frame object of `slot` through [`W22_FRAME_ARRAY_80429F50`].
///
/// # Safety
/// The frame array must be live and `slot` must be `0..=3`.
#[inline]
pub(crate) unsafe fn frame_object(slot: i32) -> usize {
    let table = platform::read_u32(W22_FRAME_ARRAY_80429F50) as usize;
    platform::read_u32(table + slot as usize * 4 + 4) as usize
}

// ===========================================================================
// Wave 106: the last `0x80040000` bucket entries.
//
// Eleven functions in two groups:
//
// * eight `0x802DCBFC` forwarders - the 48-byte thunks at `0x800408F0`,
//   `0x80041BA0`, `0x80041BD0`, `0x80043770`, `0x800437A0`, `0x80045190`,
//   `0x800451C0` and the one-argument `0x8004DB00`, whose whole body is a
//   pointer-to-member call;
// * three real bodies on the gameplay player actor - the presence-mask driver
//   `0x800441E0`, the attachment-ring builder `0x80044550` and the ground-speed
//   damper `0x80048630`.
//
// Start at [`player_ride_check`] for the mask driver or read
// `docs/COVERAGE_WAVE106_PLAYER.md`.
// ===========================================================================

// ---------------------------------------------------------------------------
// Wave 106 shared constants
// ---------------------------------------------------------------------------

/// `0x802DCBFC` - the pointer-to-member call helper.
///
/// `// observed:` the raw words at `0x802DCBFC` are `lwz r0,0(r12)` /
/// `lwz r11,4(r12)` / `lwz r12,8(r12)` / `add r3,r3,r0` / `lwzx r12,r3,r12` /
/// `lwzx r11,r12,r11` / `mtctr r11` / `bctr`: it adjusts `r3` by the first word
/// of the 12-byte descriptor in `r12`, then tail-calls the member function.
/// The wrappers below now use `interface_call3`, which resolves that descriptor
/// and forwards the `r4`/`r5` window the thunks also set.
///
/// Byte table at `0x8042B7C8` (`r2 - 0x78B8`): `// observed:` the four bytes are
/// `01 02 04 08`, the presence bit of each of the four player slots.
pub(crate) const W106_SLOT_BIT_TABLE_8042B7C8: usize = 0x8042_B7C8;

/// `0x800440C0` - the mask driver [`player_ride_check`] rewrites `+0x440` with.
///
/// `// observed:` the original call site passes the owner in `r3` and the mask
/// in `r4` (`mr r3,r29` / `rlwinm r4,r31,0,24,31`). The wave-72 Rust helper
/// [`player_no_ride_check`] takes the same two words in the opposite order, so this body
/// keeps the literal register order and calls the address directly.
pub(crate) const W106_MASK_DRIVER_800440C0: usize = 0x8004_40C0;

/// Pellet/attachment list head at `+0x3E0`; each link is
/// `{ +0x04 actor, +0x0C next }`.
pub(crate) const W106_LINK_ACTOR: usize = 0x04;
pub(crate) const W106_LINK_NEXT: usize = 0x0C;
pub(crate) const W106_LIST_HEAD: usize = 0x3E0;

/// Byte at `+0x38C` of a linked actor: only kinds `1` and `2` are considered.
pub(crate) const W106_LINK_KIND: usize = 0x38C;

/// The nine 8-byte attachment records at `+0x404..+0x443` plus the closing
/// record at `+0x444`: `{ +0x00 f32 x, +0x04 s16 angle }`.
pub(crate) const W106_RING_FIRST: usize = 0x404;
pub(crate) const W106_RING_END: usize = 0x444;

/// `+0x450` byte array: the arm countdown of each of the four slots; the linked
/// actor above arms its own slot with `0x28` frames.
pub(crate) const W106_SLOT_ARM: usize = 0x450;
pub(crate) const W106_SLOT_ARM_FRAMES: u8 = 0x28;

/// `f32` constants read by the ring builder [`make_line_data`].
///
/// | address | value | use |
/// |---|---|---|
/// | `0x8042B7DC` | `0.125` | step scale (`+0x44E` angle delta / 8) |
/// | `0x8042B7E0` | `16384.0` | first ring angle, a quarter turn |
/// | `0x8042B7E4` | `0.0` | zeroed `+0x394..+0x39C` accumulator |
/// | `0x8042B7EC` | `16.0` | x of the closing record |
/// | `0x8042B7F0` | `32.0` | closing `+0x3A0`/`+0x3A4` offset |
/// | `0x8042B7F4` | `8.0` | closing `+0x394`/`+0x398` offset |
pub(crate) const W106_STEP_SCALE_8042B7DC: f32 = 0.125;
pub(crate) const W106_FIRST_ANGLE_8042B7E0: f32 = 16384.0;
pub(crate) const W106_ZERO_8042B7E4: f32 = 0.0;
pub(crate) const W106_RING_X_8042B7EC: f32 = 16.0;
pub(crate) const W106_RING_TAIL_A_8042B7F0: f32 = 32.0;
pub(crate) const W106_RING_TAIL_B_8042B7F4: f32 = 8.0;

/// `0x80429C78` (`r13 - 0x5A08`) - the float the ring builder writes into every
/// record's x word. `// inferred:` a global player radius/scale; it sits in BSS,
/// so no image value exists to read.
pub(crate) const W106_RING_RADIUS_80429C78: usize = 0x8042_9C78;

/// `f32` constants read by the speed damper [`da_pl_base_slip_action_move`].
///
/// | address | value | use |
/// |---|---|---|
/// | `0x8042B878` | `0.0` | "stopped" test |
/// | `0x8042B874` | `1.0` | `|speed|` gate of the landing branch |
/// | `0x8042B8C4` | `0.5` | `+0x11C` halving when the caller passes 0 |
/// | `0x8042B8C8` | `1.1` | `|speed|` gate of the stop branch |
pub(crate) const W106_ONE_8042B874: f32 = 1.0;
pub(crate) const W106_HALF_8042B8C4: f32 = 0.5;
pub(crate) const W106_ONE_POINT_ONE_8042B8C8: f32 = 1.1;

// ===========================================================================
// Wave 109: the last six functions of the `0x80050000` bucket
//
// Two clusters, which share no data:
//
// * the **control/orientation** pair `0x800544F0` (the per-frame input mask to
//   `+0x10D4`/`+0x10D8` cascade, the largest single writer of those words in
//   the module) and `0x800583A0` (the two body angles `+0x1FE`/`+0x200` eased
//   toward a scene target), with the small two-point probe `0x800569C0`;
// * the **spawn bookkeeping** group: `0x8005B8A0` (order the four present
//   players by height and publish their platform), `0x8005EF50` (place the
//   four slots for a freshly entered area) and `0x800592C0` (register the 37
//   `daPlBase_c` state descriptors).
//
// `r2 = 0x80433080` and `r13 = 0x8042F680`. Every constant below was re-read
// from `work/dol/main.elf` for this pass. The `psq_l`/GQR blocks at the head of
// `0x800544F0`, `0x800569C0`, `0x8005B8A0` and `0x8005EF50` only write dead
// stack temporaries and are omitted; the `FUN_802DCDxx()` prologue calls are
// the outlined register-save stubs, so their `r3` result is the real first
// argument.
// ===========================================================================

/// `f32` `-1.0` at `0x8042B8A8` (`r2 - 0x77D8`): the left-facing sign
/// [`da_pl_base_check_bg_cross`] selects when the actor sits left of its `+0xB8` edge.
pub(crate) const W109_NEG_ONE_8042B8A8: f32 = -1.0;

/// `f32` `3.0` at `0x8042B8A0` (`r2 - 0x77E0`): the wall-probe x offset of
/// [`da_pl_base_check_bg_cross`], measured from the body edge outward and from the centre
/// inward.
pub(crate) const W109_THREE_8042B8A0: f32 = 3.0;

/// `f32` `8.0` at `0x8042B938` (`r2 - 0x7748`): the head clearance of
/// [`da_pl_base_check_bg_cross`]'s surface probe and the constant second operand of both
/// bearing calls in [`da_pl_base_calc_head_attention_angle`].
pub(crate) const W109_EIGHT_8042B938: f32 = 8.0;

/// `f32` `16.0` at `0x8042B87C` (`r2 - 0x7804`): the maximum drop accepted by
/// the `0x80075800` ground probe at the end of [`da_pl_base_check_bg_cross`].
pub(crate) const W109_SIXTEEN_8042B87C: f32 = 16.0;

/// `f32` `4.0` at `0x8042B8AC` (`r2 - 0x77D4`): the lift of the state-`8`
/// surface probe in [`da_pl_base_check_bg_cross`].
pub(crate) const W109_FOUR_8042B8AC: f32 = 4.0;

/// `f32` `2.0` at `0x8042B968` (`r2 - 0x7718`): the tolerance of that probe
/// against the actor's own height.
pub(crate) const W109_TWO_8042B968: f32 = 2.0;

/// `u32[2]` `{1, 2}` at `0x8042B9D8` (`r2 - 0x76A8`): the per-facing input
/// bits [`da_pl_base_check_bg_cross`] requires before raising `+0x10D4` bit `2`.
pub(crate) const W109_FACING_MASK_8042B9D8: usize = 0x8042_B9D8;

/// `f32` `4.0` and `f32` `0.7` at `0x8042BA24`/`0x8042BA28`
/// (`r2 - 0x765C`/`r2 - 0x7658`): the platform gap above the first ordered
/// player and the per-actor growth of that gap in [`da_py_demo_mng_execute_goal_demo_pole`].
pub(crate) const W109_GAP_8042BA24: f32 = 4.0;
pub(crate) const W109_GAP_GROWTH_8042BA28: f32 = 0.7;

/// `f32` `6.0` at `0x8042BA1C` (`r2 - 0x7664`) and `f32` `2.0` at
/// `0x8042BA20` (`r2 - 0x7660`): the two downward corrections of the platform
/// baseline in [`da_py_demo_mng_execute_goal_demo_pole`] (facing byte `2`, then any stage other than
/// `3` or `0`).
pub(crate) const W109_DROP_FACING_8042BA1C: f32 = 6.0;
pub(crate) const W109_DROP_STAGE_8042BA20: f32 = 2.0;

/// `f32` `0.0` at `0x8042BA18` (`r2 - 0x7668`): the baseline
/// [`da_py_demo_mng_execute_goal_demo_pole`] starts from before the `0x800757B0` surface query.
pub(crate) const W109_BASELINE_8042BA18: f32 = 0.0;

/// `f32` `0.1` at `0x8042BA7C` (`r2 - 0x7604`): the floor added to each
/// `0x800B2F00` random key in [`da_py_mng_create_course_init`].
pub(crate) const W109_KEY_BASE_8042BA7C: f32 = 0.1;

/// `f32` `12.0`, `f32` `24.0` and `f32` `504.0` at
/// `0x8042BA80`/`0x8042BA84`/`0x8042BA78`: the three x strides of the
/// [`da_py_mng_create_course_init`] placement.
pub(crate) const W109_STRIDE_8042BA80: f32 = 12.0;
pub(crate) const W109_STRIDE_STEP_8042BA84: f32 = 24.0;
pub(crate) const W109_GRID_X_8042BA78: f32 = 504.0;

/// `f32[4]` at `0x802EF2D8` and `0x802EF2E8`: the `(-184, 200, -208, 224)` x
/// and `(-48, -48, 0, 0)` y offsets of the fixed grid branch of
/// [`da_py_mng_create_course_init`].
pub(crate) const W109_GRID_X_802EF2D8: usize = 0x802E_F2D8;
pub(crate) const W109_GRID_Y_802EF2E8: usize = 0x802E_F2E8;

/// `0x80061110`: the per-slot predicate of [`da_py_demo_mng_execute_goal_demo_pole`] and
/// [`da_py_mng_create_course_init`]; the export prints no argument, and the slot index arrives
/// in `r3`. `// inferred:` "is this player slot already committed", from the
/// two call sites.
pub(crate) const W109_SLOT_QUERY_80061110: usize = 0x8006_1110;

/// `0x80070900`: selects the floor-height sign from the shared threshold and
/// returns the halfword through `r3`. Ghidra prints it `void`, but the call
/// site in [`da_pl_base_check_bg_cross`] stores its result, so the address is called
/// directly to keep the word.
pub(crate) const W109_HEIGHT_80070900: usize = 0x8007_0900;

/// `0x80069270` and `0x800693E0`: the two "find the interaction target"
/// queries of [`da_pl_base_calc_head_attention_angle`]. Both receive the shared probe object and a
/// three-float position; the second also receives the actor.
pub(crate) const W109_TARGET_80069270: usize = 0x8006_9270;
pub(crate) const W109_TARGET_800693E0: usize = 0x8006_93E0;

/// `0x800757E0`, `0x800757B0` and `0x80075800`: the three thin `0x80075820`
/// scroll-layer initialisers used as surface probes here. Ghidra prints them
/// `void`, but they return the initialiser's word through `r3`, and
/// [`da_pl_base_check_bg_cross`] tests it, so the addresses are called directly.
pub(crate) const W109_PROBE_800757E0: usize = 0x8007_57E0;
pub(crate) const W109_PROBE_800757B0: usize = 0x8007_57B0;
pub(crate) const W109_PROBE_80075800: usize = 0x8007_5800;

/// `0x8015F200`: `crate::game::task::step_angle_toward`, used with the
/// literal five-argument shape (value, target, divisor, max step, snap).
pub(crate) const W109_ANGLE_APPROACH_8015F200: usize = 0x8015_F200;

/// `0x801611C0`: the `(f64, f64) -> i16` bearing helper shared with the rest
/// of the actor family.
pub(crate) const W109_BEARING_801611C0: usize = 0x8016_11C0;

/// `0x800B2F00`: the random-float generator behind the placement keys of
/// [`da_py_mng_create_course_init`]. Ghidra types it `double`; the result is consumed as `f32`.
pub(crate) const W109_RANDOM_800B2F00: usize = 0x800B_2F00;

/// `0x8015F7C0`: initialises the name member of one state descriptor,
/// `(descriptor, string)`.
pub(crate) const W109_STRING_INIT_8015F7C0: usize = 0x8015_F7C0;

/// `0x8005B0F0`: the destructor fed to every state-descriptor registration.
pub(crate) const W109_STATE_DTOR_8005B0F0: usize = 0x8005_B0F0;

/// `0x803095A0`: the shared descriptor vtable stored at `+0x00` of all 37
/// state descriptors.
pub(crate) const W109_DESCRIPTOR_VTABLE_803095A0: u32 = 0x8030_95A0;

/// OR `bits` into the word at `base + offset`, keeping the export's
/// read-modify-write order (nothing is cached across a call).
///
/// # Safety
/// `base + offset` must be a writable, 4-byte-aligned word.
pub(crate) unsafe fn w109_or32(base: usize, offset: usize, bits: u32) {
    platform::write_u32(base + offset, platform::read_u32(base + offset) | bits);
}

/// Calls `addr(value, this)` (`f64` in `f1`, word in `r4`) and keeps the word
/// result.
///
/// # Safety
/// `addr` must accept that argument shape.
pub(crate) unsafe fn w109_call_f64_u32(addr: usize, value: f64, this: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f64, u32) -> u32);
    function(value, this)
}

/// Calls `addr()` and keeps its `f32` result.
///
/// # Safety
/// `addr` must be a function returning a single float.
pub(crate) unsafe fn w109_call_f32(addr: usize) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn() -> f32);
    function()
}

/// Calls the `(f64, f64) -> i16` bearing helper at `0x801611C0`.
///
/// # Safety
/// Pure computation; no pointer is involved.
pub(crate) unsafe fn w109_bearing(x: f64, y: f64) -> i16 {
    let function = crate::platform::guest_fn!(W109_BEARING_801611C0, fn(f64, f64) -> i32);
    function(x, y) as i16
}

/// Steps the `i16` at `value` toward `target` through `0x8015F200`.
///
/// # Safety
/// `value` must be a writable halfword.
pub(crate) unsafe fn w109_step_angle(value: *mut i16, target: i16, max_step: i16, snap: i16) -> i32 {
    let mut local = crate::platform::GuestLocal::<i16>::new(*value);
    let res = (platform::call5(
        W109_ANGLE_APPROACH_8015F200,
        local.as_mut_ptr() as u32,
        target as i32 as u32,
        8,
        max_step as i32 as u32,
        snap as i32 as u32,
    ) as u16 as i16) as i32;
    *value = *local;
    res
}

// ---------------------------------------------------------------------------
// 0x800592C0 - register the 37 daPlBase_c state descriptors
// ---------------------------------------------------------------------------

/// Fills one `daPlBase_c` state descriptor and registers it.
///
/// # Arguments
/// - `base`: descriptor. `+0x00` is the vtable, `+0x0C..+0x2C` the nine
///   payload words and `+0x30` the result of calling the factory.
/// - `name`: `"daPlBase_c::StateID_..."` rodata string.
/// - `data`: that state's nine-word payload block.
/// - `constructor`: the state's factory function.
///
/// # Side effects
/// Calls `0x8015F7C0(base, name)`, writes twelve words and calls
/// `0x802DC780(base, 0x8005B0F0, base - 0x0C)`.
///
/// # Safety
/// `base-0x0C..base+0x34` must be writable, `data..data+0x24` readable and
/// `name` a NUL-terminated string.
///
/// # Confidence
/// high - the call order, the rotated payload copy and the registration node
/// are literal.
pub(crate) unsafe fn w109_state_descriptor(base: usize, name: usize, data: usize, constructor: usize) {
    // observed 0x800593b4: `stw r26,0x30(r3)` stores the *result* of the
    // `bl 0x80047270` at 0x8005933c, not the factory's own address. Every
    // factory in `0x80047270..0x80047380` and `0x8004D6F0..0x8004D810` is
    // `lis r3,0x8037; addi r3,r3,0x7A04; blr`, i.e. it returns `0x80377A04`.
    let instance = call0_u32(constructor);
    platform::call2(W109_STRING_INIT_8015F7C0, base as u32, name as u32);
    // observed: the compiler copies the nine payload words in this rotated
    // order - D[6..9], D[3..6], D[0..3] - not in address order.
    ActUnkW109StateDescriptorBase::at(base).set_unk_c(platform::read_u32(data + 0x18));
    ActUnkW109StateDescriptorBase::at(base).set_unk_10(platform::read_u32(data + 0x1C));
    ActUnkW109StateDescriptorBase::at(base).set_unk_14(platform::read_u32(data + 0x20));
    ActUnkW109StateDescriptorBase::at(base).set_unk_18(platform::read_u32(data + 0x0C));
    ActUnkW109StateDescriptorBase::at(base).set_unk_1c(platform::read_u32(data + 0x10));
    ActUnkW109StateDescriptorBase::at(base).set_unk_20(platform::read_u32(data + 0x14));
    ActUnkW109StateDescriptorBase::at(base).set_unk_24(platform::read_u32(data + 0x00));
    ActUnkW109StateDescriptorBase::at(base).set_unk_28(platform::read_u32(data + 0x04));
    ActUnkW109StateDescriptorBase::at(base).set_unk_2c(platform::read_u32(data + 0x08));
    ActUnkW109StateDescriptorBase::at(base).set_unk_0(W109_DESCRIPTOR_VTABLE_803095A0);
    ActUnkW109StateDescriptorBase::at(base).set_unk_30(instance);
    crate::runtime::cpp::register_global_object(base, W109_STATE_DTOR_8005B0F0, base - 0x0C);
}

/// Registers all 37 `daPlBase_c` state descriptors.
///
/// Each descriptor is a `0x34`-byte object: the shared vtable at `+0x00`, a
/// name string initialised through `0x8015F7C0`, nine payload words at
/// `+0x0C..+0x2C` and the factory result at `+0x30`; its registration node starts `0x0C`
/// bytes earlier and is handed to `0x802DC780` together with the shared
/// destructor `0x8005B0F0`.
///
/// The 18 gameplay states sit at `+0x40` stride from `0x8035421C`; the 19
/// demo/cutscene states follow at `+0x40` stride from `0x8035476C`. Their
/// payload blocks are the contiguous nine-word records that start at
/// `0x80308BB8`, and each descriptor copies its block in the rotated order the
/// export prints.
///
/// # Original
/// - Ghidra: `FUN_800592C0` at `0x800592C0` (7620 bytes)
/// - Symbol: `__sinit_\d_a_player_base_cpp`
/// - Evidence: `work/ghidra/main-gb/export/800592c0_FUN_800592c0.c`
///
/// # Arguments
/// None; every source and destination is a BSS/rodata global.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 37 descriptors and their `-0x0C` registration nodes, and calls
/// `0x8015F7C0` plus `0x802DC780` once per descriptor.
///
/// # Safety
/// The BSS range `0x8035421C..0x80354C20` and the rodata name/payload blocks
/// must be readable and writable as described; this is start-up code.
///
/// # Confidence
/// high - every one of the 37 blocks is the same five-step sequence, and each
/// address, name string and factory is literal in the export; the meaning of
/// the nine payload words is `// unknown:` (they are only copied).
pub unsafe fn sinit_d_a_player_base_cpp() {
    // gameplay states, 0x80047270..0x80047380
    w109_state_descriptor(0x8035_421C, 0x8030_90EC, 0x8030_8BB8, 0x8004_7270); // None
    w109_state_descriptor(0x8035_425C, 0x8030_9108, 0x8030_8BDC, 0x8004_7280); // Walk
    w109_state_descriptor(0x8035_429C, 0x8030_9124, 0x8030_8C00, 0x8004_7290); // Jump
    w109_state_descriptor(0x8035_42DC, 0x8030_9140, 0x8030_8C24, 0x8004_72A0); // SitJump
    w109_state_descriptor(0x8035_431C, 0x8030_915C, 0x8030_8C48, 0x8004_72B0); // Fall
    w109_state_descriptor(0x8035_435C, 0x8030_9178, 0x8030_8C6C, 0x8004_72C0); // Land
    w109_state_descriptor(0x8035_439C, 0x8030_9194, 0x8030_8C90, 0x8004_72D0); // Crouch
    w109_state_descriptor(0x8035_43DC, 0x8030_91B0, 0x8030_8CB4, 0x8004_72E0); // Slip
    w109_state_descriptor(0x8035_441C, 0x8030_91CC, 0x8030_8CD8, 0x8004_72F0); // Turn
    w109_state_descriptor(0x8035_445C, 0x8030_91E8, 0x8030_8CFC, 0x8004_7300); // HipAttack
    w109_state_descriptor(0x8035_449C, 0x8030_9208, 0x8030_8D20, 0x8004_7310); // Swim
    w109_state_descriptor(0x8035_44DC, 0x8030_9224, 0x8030_8D44, 0x8004_7320); // JumpDai
    w109_state_descriptor(0x8035_451C, 0x8030_9240, 0x8030_8D68, 0x8004_7330); // PlayerJumpDai
    w109_state_descriptor(0x8035_455C, 0x8030_9264, 0x8030_8D8C, 0x8004_7340); // Funsui
    w109_state_descriptor(0x8035_459C, 0x8030_9280, 0x8030_8DB0, 0x8004_7350); // Kani
    w109_state_descriptor(0x8035_45DC, 0x8030_929C, 0x8030_8DD4, 0x8004_7360); // Cloud
    w109_state_descriptor(0x8035_461C, 0x8030_92B8, 0x8030_8DF8, 0x8004_7370); // AnimePlay
    w109_state_descriptor(0x8035_465C, 0x8030_92D8, 0x8030_8E1C, 0x8004_7380); // WaitJump

    // demo states, 0x8004D6F0..0x8004D810
    w109_state_descriptor(0x8035_476C, 0x8030_92F8, 0x8030_8E40, 0x8004_D6F0); // DemoNone
    w109_state_descriptor(0x8035_47AC, 0x8030_9318, 0x8030_8E64, 0x8004_D700); // DemoStartWait
    w109_state_descriptor(0x8035_47EC, 0x8030_933C, 0x8030_8E88, 0x8004_D710); // DemoWait
    w109_state_descriptor(0x8035_482C, 0x8030_935C, 0x8030_8EAC, 0x8004_D720); // DemoInDokanU
    w109_state_descriptor(0x8035_486C, 0x8030_9380, 0x8030_8ED0, 0x8004_D730); // DemoInDokanD
    w109_state_descriptor(0x8035_48AC, 0x8030_93A4, 0x8030_8EF4, 0x8004_D740); // DemoInDokanR
    w109_state_descriptor(0x8035_48EC, 0x8030_93C8, 0x8030_8F18, 0x8004_D750); // DemoInDokanL
    w109_state_descriptor(0x8035_492C, 0x8030_93EC, 0x8030_8F3C, 0x8004_D760); // DemoOutDokanU
    w109_state_descriptor(0x8035_496C, 0x8030_9410, 0x8030_8F60, 0x8004_D770); // DemoOutDokanD
    w109_state_descriptor(0x8035_49AC, 0x8030_9434, 0x8030_8F84, 0x8004_D780); // DemoOutDokanR
    w109_state_descriptor(0x8035_49EC, 0x8030_9458, 0x8030_8FA8, 0x8004_D790); // DemoOutDokanL
    w109_state_descriptor(0x8035_4A2C, 0x8030_947C, 0x8030_8FCC, 0x8004_D7A0); // DemoOutDokanRoll
    w109_state_descriptor(0x8035_4A6C, 0x8030_94A4, 0x8030_8FF0, 0x8004_D7B0); // DemoInWaterTank
    w109_state_descriptor(0x8035_4AAC, 0x8030_94C8, 0x8030_9014, 0x8004_D7C0); // DemoOutWaterTank
    w109_state_descriptor(0x8035_4AEC, 0x8030_94F0, 0x8030_9038, 0x8004_D7D0); // DemoRailDokan
    w109_state_descriptor(0x8035_4B2C, 0x8030_9514, 0x8030_905C, 0x8004_D7E0); // DemoDown
    w109_state_descriptor(0x8035_4B6C, 0x8030_9534, 0x8030_9080, 0x8004_D7F0); // DemoNextGotoBlock
    w109_state_descriptor(0x8035_4BAC, 0x8030_955C, 0x8030_90A4, 0x8004_D800); // DemoGoal
    w109_state_descriptor(0x8035_4BEC, 0x8030_9580, 0x8030_90C8, 0x8004_D810); // DemoControl
}

// ===========================================================================
// Wave 210 lane A - the character-roster slot bookkeeping at
// 0x80060110..0x80060720.
//
// Ten bodies. They are the small, tightly coupled layer that sits between the
// four-entry roster tables of wave 88 (`0x80354E50` handles, `0x80354E60`
// slot -> character id, `0x80354E90` per-character counters, `0x80354EA0`
// per-character auxiliary counts) and the sparse "slot handle" object the rest
// of the game passes around:
//
// * [`da_py_mng_get_player_index`] maps a character id back to its slot;
// * [`da_py_mng_change_item_kinopio_plr_no`] is the handle validity test every other body runs first -
//   it resolves the handle through `0x8005F900`, asks the actor's vtable entry
//   `0xE0` whether the slot is still live, and zeroes the handle when it is;
// * [`da_py_mng_get_coin_all`] / [`da_py_mng_inc_coin`] are the per-frame tally and its driver;
// * [`da_py_mng_add_rest`] / [`da_py_mng_inc_rest_all`] add to a per-character counter with a
//   `0x63` ceiling, optionally posting the `0xB1`/`0xB2` effect pair;
// * [`da_py_mng_dec_rest`] / [`da_py_mng_add_score`] spend and add to the two totals;
// * [`da_py_mng_set_course_in_star_bgm`] / [`da_py_mng_start_star_bgm`] are the pause/resume pair for the
//   `0x8042A4A8` sound object.
//
// All ten are `r13`/`r2` small-data code in the sense of Ghidra's
// `unaff_r13` / `unaff_r2`: the decompiler never saw the SDA base load, so
// every export prints `*(int *)(unaff_r13 + -0xNNNN)` instead of an address.
// The bases are the ones this module already fixes (`r13 = 0x8042F680`,
// `r2 = 0x80433080`), so each offset is resolved below and named. The three
// constants that were still unnamed are `r13 - 0x7D7C`, `r13 - 0x7D80` and
// `r13 - 0x7D78` (two `0x63` ceilings and one `0x3B9AC9FF` ceiling) and
// `r2 - 0x75E8` (`0.5f`); they are read out of `work/dol/main.elf`.
// ===========================================================================

// ---------------------------------------------------------------------------
// Wave-210 lane-A constants
// ---------------------------------------------------------------------------

/// SDA word at `0x80427904` (`r13 - 0x7D7C`): the ceiling the roster tally from
/// [`da_py_mng_get_coin_all`] is compared against. `// observed:` the image holds `99`.
pub(crate) const W210_AUX_CEILING_80427904_A: usize = 0x8042_7904;

/// SDA word at `0x80427900` (`r13 - 0x7D80`): the ceiling [`da_py_mng_add_rest`]
/// clamps a per-character counter to. `// observed:` the image holds `99`.
pub(crate) const W210_COUNTER_CEILING_80427900_A: usize = 0x8042_7900;

/// SDA word at `0x80427908` (`r13 - 0x7D78`): the ceiling [`da_py_mng_add_score`]
/// clamps the shared running total to. `// observed:` the image holds
/// `0x3B9AC9FF` (999999999).
pub(crate) const W210_TOTAL_CEILING_80427908_A: usize = 0x8042_7908;

/// SDA word at `0x80429CE4` (`r13 - 0x599C`): bit `0` is the "sound paused"
/// latch shared by [`da_py_mng_set_course_in_star_bgm`] and [`da_py_mng_start_star_bgm`]. `// inferred:` the two
/// bodies are mirror images of one another around this single bit and both
/// then call `0x8019BC50(object, 4)`.
pub(crate) const W210_SOUND_PAUSE_80429CE4_A: usize = 0x8042_9CE4;

/// The `float` at `0x8042BA98` (`r2 - 0x75E8`). `// observed:` `0x3F000000`,
/// i.e. `0.5f`. It scales the scene object's `+0x40`/`+0x44` pair before the
/// pair is added to the `+0x38`/`+0x3C` position.
pub(crate) const W210_HALF_8042BA98_A: f32 = 0.5;

/// Scene-object offsets used by the two effect postings: the position at
/// `+0x38`/`+0x3C` and the half-extent pair at `+0x40`/`+0x44`. Same object as
/// [`W22_SCENE_80429E00`].
pub(crate) const W210_SCENE_X: usize = 0x38;
pub(crate) const W210_SCENE_Y: usize = 0x3C;
pub(crate) const W210_SCENE_HALF_W: usize = 0x40;
pub(crate) const W210_SCENE_HALF_H: usize = 0x44;

/// Actor-vtable slot a slot handle is tested through in [`da_py_mng_change_item_kinopio_plr_no`].
pub(crate) const W210_ALIVE_SLOT: usize = 0xE0;

/// `0x800CE9D0` - bump one per-slot sound-manager counter: `(manager, slot)`.
/// The export shows `param_1 + slot * 4 + 0x28 += 1`.
pub(crate) const W210_SOUND_MANAGER_BUMP_800CE9D0_A: usize = 0x800C_E9D0;

/// `0x800CE950` - add to one per-slot sound-manager counter, clamped at
/// `1000000`: `(manager, delta, slot)`.
pub(crate) const W210_SOUND_MANAGER_ADD_800CE950_A: usize = 0x800C_E950;

/// `0x80069530` - the ownership mask word for a slot, from the `0x802EF3A8`
/// table (or `0` while `0x80069520` is non-zero).
pub(crate) const W210_SLOT_MASK_80069530_A: usize = 0x8006_9530;

/// `0x8006A3F0` - convert the scene-local two-float pair into the effect
/// space: `(dst: *mut f32[2], src: *const f32[2])`.
pub(crate) const W210_POSITION_PROJECT_8006A3F0_A: usize = 0x8006_A3F0;

/// `0x80198C30` - bind an effect descriptor: `(owner, id, position, mask)`.
/// Same callee as wave 97's `W97_DESCRIPTOR_BIND_80198C30`.
pub(crate) const W210_DESCRIPTOR_BIND_80198C30_A: usize = 0x8019_8C30;

/// `0x80195380` - the three-argument sound/message call
/// `(dispatcher, id, mask)`; wave 97 calls it with id `0x79`.
pub(crate) const W210_SOUND_CALL_80195380_A: usize = 0x8019_5380;

/// `0x8019BC50` - set a sound-object mode: `(object, mode)`.
pub(crate) const W210_SOUND_SET_8019BC50_A: usize = 0x8019_BC50;

/// `0x800E24B0` - the spawn-manager request: `(manager, id, slot, flag)`.
pub(crate) const W210_SPAWN_800E24B0_A: usize = 0x800E_24B0;

// ===========================================================================
// Wave 210, lane B - the `0x80060750..0x80060F20` slot-presence, nearest-actor
// and character-select effect callbacks.
//
// The ten bodies sit between the wave-88/91/103 spawn-slot helpers
// (`0x8005F8C0..0x8005FFB0`, which own the two adjacent four-word id tables at
// `0x80354E10`/`0x80354E20`) and the character-select lifecycle cluster. They
// share the `0x80354EB0` countdown pair, the `0x80429CE4` presence-mask word,
// the `0x8042A008` owner table, the `0x8042A4A8` game-sound object and the
// four fixed BSS row/flag words below.
//
// All constants re-read from `work/dol/main.elf`, with `r2 = 0x80433080` and
// `r13 = 0x8042F680` as the module records.
// ===========================================================================

/// BSS flag word at `0x80429CE4` (`r13 - 0x599C`): the three presence bits
/// this lane drives. Bit 0 = "every live slot's `+0x1070` word has reached
/// `> 60`", bit 1 = "the `0x4B` event-flag scan is running", bit 2 = "the
/// two-or-more-player cue is up".
pub(crate) const W210_PRESENCE_80429CE4_B: usize = 0x8042_9CE4;

/// BSS byte at `0x80429CF0` (`r13 - 0x5990`): latched once the three
/// `0x80355CB0` effect rows have been seeded.
pub(crate) const W210_ROWS_SEEDED_80429CF0_B: usize = 0x8042_9CF0;

/// BSS four-word id table at `0x80354E20`, immediately after the wave-88
/// slot table A: the ids handed to `0x80162D00` by [`da_py_mng_delete_culling_yoshi`] and
/// [`da_py_mng_init_yoshi_priority`].
pub(crate) const W210_SLOT_IDS_80354E20_B: usize = 0x8035_4E20;

/// BSS three-word row table at `0x80355CB0`: `0x152`, `0x151`, `0x150`,
/// seeded once and indexed by "other live slots minus one".
pub(crate) const W210_EFFECT_ROWS_80355CB0_B: usize = 0x8035_5CB0;

/// `0.5f` at `0x8042BA98` (`r2 - 0x75E8`): the half-extent applied to the
/// scene object's `+0x40`/`+0x44` axes to place the search point.
pub(crate) const W210_HALF_EXTENT_8042BA98_B: usize = 0x8042_BA98;

/// `0.0f` at `0x8042BA68` (`r2 - 0x7618`): the initial best distance.
pub(crate) const W210_BEST_START_8042BA68_B: usize = 0x8042_BA68;

/// `3800.0f` at `0x8042BA9C` (`r2 - 0x75E4`): the height of the second
/// ship-attack effect.
pub(crate) const W210_EFFECT_HEIGHT_8042BA9C_B: usize = 0x8042_BA9C;

/// `0x8016C890` - the five-argument effect spawner (`name, 0, position, 0, 0`).
pub(crate) const FN_8016C890_B: usize = 0x8016_C890;

/// `0x80162510` - the recursive base-actor retire (sets `+0x0B` and calls the
/// `+0x38` vtable slot).
pub(crate) const FN_80162510_B: usize = 0x8016_2510;

/// `0x80139950` - resolve a player's partner object; returns `0` when none.
pub(crate) const FN_80139950_B: usize = 0x8013_9950;

/// `0x80060FE0` - renumber the actor's `+0x1036` draw-order byte. Translated
/// by another lane; still called by address here.
pub(crate) const FN_80060FE0_B: usize = 0x8006_0FE0;

// ===========================================================================
// Wave 210, lane C - the 0x80060FE0..0x800618B0 run
//
// Ten bodies from the four-player character-slot machinery and the anchor
// object that follows it:
//
//   * 0x80060FE0 / 0x80061080 / 0x800610E0 / 0x80061110 / 0x80061160 -
//     bookkeeping over the four gameplay slots (`0x80354E10`..`0x80354EA0`),
//     the presence mask and the three SDA limit words.
//   * 0x800613B0 - the twelfth copy of the shared handler getter.
//   * 0x80061540 - the four-way selector dispatch onto the class scans at
//     `0x800613C0` / `0x80061420` / `0x80061480` / `0x800614E0`.
//   * 0x80061590 / 0x800616A0 - the anchor recorder and the anchor follower:
//     `+0x3D4`..`+0x3DC` hold the local offset in the anchor's frame and
//     `+0x3E4` selects how it is interpreted (world delta, single axis, or a
//     rotated X/Y pair around Z).
//   * 0x800618B0 - the "registered" notify hook.
//
// The two tables used below already exist in this file from wave 88
// (`W88_SLOT_CHAR_ID_80354E60`, `W88_BLOCK_80354E70`, `W88_CHAR_FLAGS_80354E80`,
// `W88_CHAR_COUNTER_80354E90`, `W88_CHAR_AUX_80354EA0`), as do the two SDA slot
// words from waves 88/98 and the shared trig helpers from wave 103.
// ===========================================================================

// ---------------------------------------------------------------------------
// Callees and constants used by this run (all lane-suffixed).
// ---------------------------------------------------------------------------

/// `0x80060200() -> i32` - sum of the four per-character aux words at
/// [`W88_CHAR_AUX_80354EA0`], read through the character ids of the four slots.
///
/// observed: the export is exactly
/// `(&DAT_80354ea0)[A[0]] + ... + (&DAT_80354ea0)[A[3]]`.
pub(crate) const FN_80060200_C: usize = 0x8006_0200;

/// `0x8006CED0(out3, object)` - writes `object+0xAC/+0xB0/+0xB4` plus the
/// `+0xD0/+0xD4/+0xD8` offsets into a three-float block.
///
/// `// inferred:` the offset triple is the anchor-local drift the follower adds
/// back, so the helper yields "the object's position plus its bias".
pub(crate) const FN_8006CED0_C: usize = 0x8006_CED0;

/// All four class scans behind [`da_light_base_search_parent`] are translated in this module:
/// [`find_obj_1e9_by_tag_nibble_800613c0`] (class `0x1E9`, tag nibble `(word >> 4) & 0xF`),
/// [`find_obj_1c0_by_tag_byte_80061420`] (class `0x1C0`, tag byte `word >> 0x18`),
/// [`find_obj_1a3_by_tag_byte_80061480`] (class `0x1A3`, byte `+0x39C`) and [`find_obj_1a4_by_tag_byte_800614e0`]
/// (class `0x1A4`, byte `+0x3E2`). They are called directly, so this lane
/// retires the two former `FN_SCAN_*` address constants.

/// `0x80429CFA` (`r13 - 0x5986`): the SDA filter byte. Bit `3` is documented by
/// the `engine::display` lane; here the whole byte is ANDed with the player's
/// `+0x38E` byte.
pub(crate) const SDA_FILTER_80429CFA_C: usize = 0x8042_9CFA;

/// `0x80427900` (`r13 - 0x7D80`): signed upper bound for the per-character
/// counter at [`W88_CHAR_COUNTER_80354E90`]; values outside `0..=limit` are
/// reset to `5` by [`da_py_mng_check_correct_create_info`].
pub(crate) const W210_LIMIT_80427900_C: usize = 0x8042_7900;

/// `0x80427904` (`r13 - 0x7D7C`): signed upper bound for the aux-word total
/// computed by [`FN_80060200_C`]; above it the four slots' aux words are
/// cleared.
pub(crate) const W210_TOTAL_LIMIT_80427904_C: usize = 0x8042_7904;

/// `0x80427908` (`r13 - 0x7D78`): signed floor for the SDA word at
/// [`W88_WORD_80429CC0`]; the word is clamped down to it.
pub(crate) const W210_FLOOR_80427908_C: usize = 0x8042_7908;

/// `0x8042BAA0` (`r2 - 0x75E0`): the `f32` angle unit used by [`da_light_base_rotation_move`].
///
/// observed: the word in `work/dol/main.elf` is `0x3B800000`, i.e.
/// `0.00390625` = `1/256`. It converts the 65536-per-turn angle into the
/// 256-per-turn argument of [`W103_SIN_80237BD0`] / [`W103_COS_80237C40`].
pub(crate) const F32_ANGLE_UNIT_8042BAA0_C: usize = 0x8042_BAA0;

// ---------------------------------------------------------------------------
// 0x800613B0 - the shared handler getter
// ---------------------------------------------------------------------------

/// Returns the shared handler address `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_800613B0` at `0x800613B0` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Move<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/800613b0_FUN_800613b0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is `lis`/`addi` plus `blr`.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - byte-identical to the other getters of this constant in the module
/// (for example [`const_s_state_id_if_base_id_search_s_state_id`] in the wave-210 lane-E block).
pub unsafe fn const_s_state_id_if_base_id_move_s_state_id_800613b0() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ===========================================================================
// Wave 210, lane D - the `0x80061950..0x80062260` anchor / name-matching
// cluster.
//
// Ten leaves around the `+0x3D0` anchor record: the `(kind, id)` actor lookup
// and its refresher, two null-guarded teardown wrappers, the five-deep
// `+0x30` chain walker, the "same name suffix after the last ':'" comparator,
// the two pointer-to-member invoke wrappers, the diagonal-extent/position
// setter and the one-shot release gate.
//
// Field offsets are literal in each body because the cluster uses a single
// object layout; the SDA constants were re-read from `work/dol/main.elf`
// (`r2 = 0x80433080`).
// ===========================================================================

/// `FUN_80061540` - actor lookup by `(kind, id)`; returns the object or `0`.
pub(crate) const FN_80061540_D: usize = 0x8006_1540;

/// `FUN_80061590` - latch the anchor record (`+0x3D0` object and, for kind
/// `0`, the `+0x3D4..+0x3DC` offset from the found actor's position).
pub(crate) const FN_80061590_D: usize = 0x8006_1590;

/// `FUN_800616A0` - apply the latched anchor record to the current frame.
pub(crate) const FN_800616A0_D: usize = 0x8006_16A0;

/// `FUN_8015F800` - null- and count-guarded release of a resource handle.
pub(crate) const FN_8015F800_D: usize = 0x8015_F800;

/// `FUN_802B9280` - `FUN_802B8F70(handle, 0)`, the actual free.
pub(crate) const FN_802B9280_D: usize = 0x802B_9280;

/// `FUN_802E1C40` - `strrchr`; returns the last occurrence of the byte or `0`.
pub(crate) const FN_802E1C40_D: usize = 0x802E_1C40;

/// `FUN_802E1AB4` - `strcmp`; `0` when the strings are equal.
pub(crate) const FN_802E1AB4_D: usize = 0x802E_1AB4;

/// `FUN_80062600` - stores three words at `+0x3DC`, `+0x3E0`, `+0x3E4`.
pub(crate) const FN_80062600_D: usize = 0x8006_2600;

/// `DAT_80355D0C` - zero-initialised BSS global (the `.bss` segment is
/// `0x80351680..0x8042FC3C`), passed by address to the `+0x394` method.
pub(crate) const DAT_80355D0C_D: usize = 0x8035_5D0C;

/// `0.5f` at `0x8042BAA8` (`r2 - 0x75D8`).
pub(crate) const F32_HALF_8042BAA8_D: f32 = 0.5;

/// `-0.5f` at `0x8042BAAC` (`r2 - 0x75D4`).
pub(crate) const F32_NEG_HALF_8042BAAC_D: f32 = -0.5;

/// `1.5f` at `0x8042BAB0` (`r2 - 0x75D0`).
pub(crate) const F32_ONE_AND_HALF_8042BAB0_D: f32 = 1.5;

/// `0.0f` at `0x8042BAB4` (`r2 - 0x75CC`), the "no tilt" word.
pub(crate) const F32_ZERO_8042BAB4_D: f32 = 0.0;

/// Invokes the pointer-to-member function stored at `pmf`.
///
/// `FUN_802DCBFC` is the Metrowerks member-pointer thunk: it is entered with
/// the PMF address in `r12`, the object in `r3`, and the call arguments already
/// in `r4`/`r5`. Its body is only
///
/// ```text
/// delta = pmf[0];  index = pmf[1];  base = pmf[2];
/// this += delta;
/// if (index >= 0) base = *(u32 *)(*(u32 *)(base + this) + index);
/// tail-call base(this, r4, r5);
/// ```
///
/// The `r12` convention cannot be expressed in the Rust ABI, so the thunk is
/// reimplemented here; the two callers below are its only users in this lane.
///
/// # Safety
/// `pmf` must point at a live 12-byte member-pointer record and the selected
/// method must accept `(this, u32, u32)`.
pub(crate) unsafe fn invoke_pmf_d(pmf: usize, object: usize, arg1: u32, arg2: u32) {
    let delta = ActUnkInvokePmfDPmf::at(pmf).unk_0() as isize;
    let index = ActUnkInvokePmfDPmf::at(pmf).unk_4();
    let base = ActUnkInvokePmfDPmf::at(pmf).unk_8() as isize;
    let adjusted = object as isize + delta;
    let mut target = base;
    if index >= 0 {
        let vtable = platform::read_u32((base + adjusted) as usize) as isize;
        target = platform::read_u32((vtable + index as isize) as usize) as isize;
    }
    let _ = platform::call3(target as usize, adjusted as u32, arg1, arg2);
}

// ===========================================================================
// Wave 210, lane E - the 0x800622A0..0x800625A0 run
//
// Ten bodies from the "actor with a byte tag" family: two object-release
// helpers, two identical constant getters, two registry scans that find the
// actor whose tag byte matches, the pair that combines them, the local-offset
// recorder, the rotate-and-place transform, and the two callers that bind a
// found actor into the transform (one of them also notifying the interface at
// `+0x394`).
//
// The state object handed to these bodies is a scene actor: `+0xAC`/`+0xB0`
// are its world X/Y, `+0x104` a signed 16-bit facing angle, `+0x394` the
// vtable-bearing interface member, and `+0x3D0..+0x3D8` the scratch triple this
// run fills in (local X offset, local Y offset, source id word).
// ===========================================================================

// ---------------------------------------------------------------------------
// Callees and constants used by this run (all lane-suffixed).
// ---------------------------------------------------------------------------

/// `0x80162D50(class, previous) -> object` - walk the live-object registry.
///
/// `// inferred:` the only callers pass a small class word (`0x1A3`, `0x1A4`)
/// and the previous result (`0` to start), and stop on `0`, which is the
/// iterate-a-singly-linked-list shape.
pub(crate) const FN_80162D50_E: usize = 0x8016_2D50;

/// `0x80162D00(id) -> object` - look one registered object up by its id word.
///
/// `// inferred:` [`da_rot_objs_base_rotation_move_25a0`] passes the id word that [`da_rot_objs_base_set_parent_info`]
/// copied into `+0x3D8`, so the pair is "remember the id, resolve it later".
pub(crate) const FN_80162D00_E: usize = 0x8016_2D00;

/// `0x80237C40(angle) -> f64`: cosine. The argument is in 256-units-per-turn
/// angle space, not radians.
pub(crate) const FN_COS_80237C40_E: usize = 0x8023_7C40;
/// `0x80237BD0(angle) -> f64`: sine, same angle space as [`FN_COS_80237C40_E`].
pub(crate) const FN_SIN_80237BD0_E: usize = 0x8023_7BD0;

/// `0x8042BAB8` (`r2 - 0x75C8`): the `f32` angle unit, `0.00390625` (`1/256`).
///
/// observed: the word in `work/dol/main.elf` is `0x3B800000`. It converts the
/// actor's signed 16-bit angle (65536 per turn) into the 256-per-turn value the
/// two table-driven trig helpers above expect.
pub(crate) const F32_ANGLE_UNIT_8042BAB8_E: usize = 0x8042_BAB8;

/// `0x80355D8C`: the argument handed to interface slot `+0x18` after a
/// successful placement.
///
/// `// unknown:` the object at that address is not decoded here; it is passed
/// by address only.
pub(crate) const S_INTERFACE_ARG_80355D8C_E: usize = 0x8035_5D8C;

/// Calls a `f64 -> f64` helper by absolute address.
#[inline]
pub(crate) unsafe fn call_f64_E(addr: usize, value: f64) -> f64 {
    let function = crate::platform::guest_fn!(addr, fn(f64) -> f64);
    function(value)
}

// ---------------------------------------------------------------------------
// 0x80062300 / 0x80062310 - the shared default-handler constant
// ---------------------------------------------------------------------------

/// Returns the shared handler address `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_80062300` at `0x80062300` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Search<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80062300_FUN_80062300.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `lis`/`addi` of the address plus `blr`.
pub unsafe fn const_s_state_id_if_base_id_search_s_state_id() -> usize {
    0x8037_7A04
}

/// Returns the shared handler address `0x80377A04` (same body as
/// [`const_s_state_id_if_base_id_search_s_state_id`]).
///
/// # Original
/// - Ghidra: `FUN_80062310` at `0x80062310` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Move<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80062310_FUN_80062310.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body is a constant.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - byte-identical to [`const_s_state_id_if_base_id_search_s_state_id`].
pub unsafe fn const_s_state_id_if_base_id_move_s_state_id_80062310() -> usize {
    0x8037_7A04
}

// ===========================================================================
// Wave 210, lane F: the dokan-style model actor at `0x80062600..0x800630B0`
// ===========================================================================
//
// Ten bodies from the actor family that owns the `obj_dokan` model set and the
// `+0x394` model context. The class shape is the one this module already
// documents for the neighbouring dokan code: class vtable at `+0x60`, position
// at `+0xAC..+0xB4`, heading at `+0x104`, owning-player byte at `+0x38D`, model
// context at `+0x394`, loaded BRRES at `+0x3B0`, main model at `+0x3B4`, 32
// `B` parts at `+0x3C0` (stride `0xC`), cap model at `+0x540`, angle copies at
// `+0x54C..+0x554`.
//
// | address | Rust function | role |
// |---|---|---|
// | `0x80062600` | [`hash_a0098770_c9_e8_e12_a`] | store the three-word setup block `+0x3DC..+0x3E4` |
// | `0x80062610` | [`da_rot_objs_base_create`] | gate on virtual `+0xE0`, then bind model variant `params & 0xFF` |
// | `0x80062B60` | [`s_f_state_id_c_da_rot_objs_base_c_dt`] | `(ptr, count)` release: teardown, then free when `count > 0` |
// | `0x80062BC0` | [`s_f_state_virtual_id_c_da_rot_objs_base_c_dt`] | second copy, same body plus a dead duplicate null test |
// | `0x80062D00` | [`s_f_state_virtual_id_c_da_rot_objs_base_c_super_id`] | probe five `+0x30` children on vtable `+0x0C`, then recurse |
// | `0x80062DE0` | [`s_f_state_id_c_da_rot_objs_base_c_is_same_name`] | compare the virtual name with a path after the last `:` |
// | `0x80062EA0` | [`s_f_state_id_c_da_rot_objs_base_c_execute_state`] | pointer-to-member forwarder, descriptor at `first + 0x18` |
// | `0x80062ED0` | [`s_f_state_id_c_da_rot_objs_base_c_finalize_state`] | pointer-to-member forwarder, descriptor at `first + 0x24` |
// | `0x80062F00` | [`create_80062f00`] | spawn/init: decode `+0x04`, build the model set, project and sound |
// | `0x800630B0` | [`create_mdl_800630b0`] | load `g3d/obj_dokan.brres` and create one + 32 + one models |
//
// `functions.tsv` reports 16/140/88/92/224/136/48/48/368/336 bytes. Every size
// was re-checked against the prologue and the `blr` (`0x8006260C`,
// `0x80062698`, `0x80062BB4`, `0x80062C18`, `0x80062DDC`, `0x80062E64`,
// `0x80062ECC`, `0x80062EFC`, `0x8006306C`, `0x800631FC`), and all ten extents
// are exact, i.e. no prologue or alignment artefact in this run.
//
// `no_std`; every call is an original callee reached by address.

// ---------------------------------------------------------------------------
// Callees and data outside this lane (called/read by address; not translated
// here). Names already established in this module are reused.
// ---------------------------------------------------------------------------

/// `0x80062520(this, index) -> u32`: resolves and binds the model variant
/// `index`, then hands `0x80355D8C` to the model context's `+0x18` slot.
pub(crate) const FN_80062520_F: usize = 0x8006_2520;

/// `0x80355D4C`: BSS word handed to the model context's `+0x18` slot when the
/// variant lookup fails. `// inferred:` the "empty animation" descriptor, by
/// analogy with `0x80355D8C` in [`FN_80062520_F`].
pub(crate) const DAT_80355D4C_F: usize = 0x8035_5D4C;

/// `0x80309C38`: `"obj_dokan_A"`, first entry of the main-model name table.
pub(crate) const DOKAN_A_NAME_80309C38_F: usize = 0x8030_9C38;
/// `0x80309C44`: `"obj_dokan_CU"`, second entry of the main-model name table.
pub(crate) const DOKAN_CU_NAME_80309C44_F: usize = 0x8030_9C44;
/// `0x80309C60`: `"obj_dokan_B"`, the name every one of the 32 segments uses.
pub(crate) const DOKAN_B_NAME_80309C60_F: usize = 0x8030_9C60;
/// `0x80309C78`: `"g3d/obj_dokan.brres"`, passed as the BRRES path.
pub(crate) const DOKAN_BRRES_80309C78_F: usize = 0x8030_9C78;
/// `0x80309C8C`: `"obj_dokan"`, passed as the BRRES name.
pub(crate) const DOKAN_MAIN_NAME_80309C8C_F: usize = 0x8030_9C8C;

/// `0x80309C54`: `u32[4]` = `{0x80309C38, 0x80309C44, 0x80309C38, "obj_"}`,
/// indexed by the mode word at `+0x640`. Only indices `0..=2` are valid
/// pointers; index `3` reads the first four bytes of the `"obj_dokan_B"`
/// string, exactly as the original does.
pub(crate) const DOKAN_A_TABLE_80309C54_F: usize = 0x8030_9C54;
/// `0x80309C6C`: `u32[3]` = `{0x80309C60, 0x80309C60, 0x80309C38}`, the cap
/// model name table, again indexed by `+0x640`.
pub(crate) const DOKAN_CAP_TABLE_80309C6C_F: usize = 0x8030_9C6C;

// ---------------------------------------------------------------------------
// 0x80062600 - store the three-word setup block
// ---------------------------------------------------------------------------

/// Stores three caller words at `+0x3DC`, `+0x3E0` and `+0x3E4`.
///
/// # Original
/// - Ghidra: `FUN_80062600` at `0x80062600` (16 bytes)
/// - Symbol: `hash_A0098770_C9E8E12A`
/// - Evidence: `work/ghidra/main-gb/export/80062600_FUN_80062600.c`
/// - observed: `blr` at `0x8006260C`, so the 16-byte size is the real extent.
///
/// # Arguments
/// - `this`: actor owning the setup block.
/// - `first`: stored at `+0x3DC`.
/// - `second`: stored at `+0x3E0`.
/// - `third`: stored at `+0x3E4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three word stores; no calls.
///
/// # Safety
/// `this + 0x3DC..+0x3E8` must be writable.
///
/// # Confidence
/// high - the three `stw` and the `blr` are the whole function. Two REL call
/// sites in `crate::game::bases` pass `(this, start, end, constructor)` and
/// describe the triple as a range/constructor binder; that role is
/// `// inferred:` from those call sites, the stores themselves are literal.
pub unsafe fn hash_a0098770_c9_e8_e12_a(this: usize, first: u32, second: u32, third: u32) {
    PlUnk80062600::at(this).set_unk_3dc(first);
    PlUnk80062600::at(this).set_unk_3e0(second);
    PlUnk80062600::at(this).set_unk_3e4(third);
}

// ===========================================================================
// Wave 211, lane A - the dokan actor's model placement, anchor follower and
// per-frame gate at `0x80063200..0x80063E58`
// ===========================================================================
//
// Ten bodies from the class that wave 210 lane F built
// (`0x80062600..0x800630B0`): the `obj_dokan` actor, identified by its
// `+0x3B0` BRRES handle, its `+0x3B4` main model, the 32 `obj_dokan_B` parts at
// `+0x3C0` (stride `0xC`) and the `obj_dokan_*` cap at `+0x540`. The lane is
// the placement/follower half of that class:
//
// | address | Rust function | role |
// |---|---|---|
// | `0x80063200` | [`execute_80063200`] | per-frame gate: despawn path or advance the `+0x558` track |
// | `0x80063270` | [`draw_80063270`] | lay the main model, `count-2` parts and the cap along the heading |
// | `0x800636E0` | [`set_dokan_unit`] | dispatch the `+0x640` mode to class slot `+0xEC`/`+0xF0`/`+0xF4` |
// | `0x80063820` | [`da_spin_child_base_search_parent`] | linear scan for class `0x23C` with tag byte `+0x438` |
// | `0x80063880` | [`da_spin_child_base_set_parent_info`] | remember an anchor object's first word at `+0x3D0` |
// | `0x80063890` | [`da_spin_child_base_move_with_parent`] | drive one world axis from the anchor's `+0x434` speed |
// | `0x80063900` | [`da_spin_child_base_move_with_parent_3900`] | resolve `+0x3D0` and re-apply the axis drive |
// | `0x80063960` | [`da_spin_child_base_set_parent_info_3960`] | attach a freshly found anchor and rebuild its pose |
// | `0x80063AC0` | [`da_spin_child_base_execute`] | per-frame update: track step, then anchor or despawn |
// | `0x80063E00` | [`s_f_state_id_c_da_spin_child_base_c_dt`] | release the object and optionally free it |
//
// Object map observed across the band (same layout wave 210 lane F documents):
//
// | offset | type | role |
// |---|---:|---|
// | `+0x04` | `u32` | spawn parameter word; bits `16..24` are the body length count |
// | `+0x60` | `u32` | class vtable |
// | `+0x7C` | 12 `f32` | pose matrix written by `0x801C0BD0` |
// | `+0xAC..+0xB4` | 3 `f32` | scene position |
// | `+0xDC..+0xE4` | 3 `f32` | scale triple handed to `0x8016A150` |
// | `+0x100..+0x104` | 3 `u16` | rotation triple (Z, Y, X) |
// | `+0x394` | object | model context (its own vtable at the first word) |
// | `+0x3B4` | object | main model adapter |
// | `+0x3C0` | 32 x `0xC` | part adapters, `obj_dokan_B` |
// | `+0x540` | object | cap model adapter |
// | `+0x558` | record | kinematic track driven by `0x8007FDA0` |
// | `+0x640` | `u32` | model mode, indexes the name and cap-offset tables |
// | `+0x644` | `f32` | body length, `16.0f * count` |
// | `+0x648` | `f32` | per-frame timer tested by [`execute_80063200`] |
// | `+0x650` / `+0x652` | `u16` | heading copies written by `create_80062f00` |
// | `+0x3D0` | `u32` | current anchor handle |
// | `+0x3D4` | `f32` | anchor-driven rate |
// | `+0x3D8` | `f32` | anchor-driven base coordinate |
// | `+0x3DD` | `u8` | anchor-driven axis selector |
//
// **Size verification.** `functions.tsv` reports
// `112/932/80/88/12/108/84/124/156/88` bytes. Each extent was re-checked
// against the prologue and the closing `blr`: `0x8006326C`, `0x80063610`,
// `0x80063730`, `0x80063874`, `0x80063888`, `0x800638F8`, `0x80063950`,
// `0x800639D8`, `0x80063B58` and `0x80063E54`. All ten are exact, so none of
// these rows is a prologue/alignment artefact. The lane target list quoted
// **20 bytes** for `0x80063270`; that is a transcription slip - the prologue
// (`stwu r1,-0xC0` plus fourteen `stfd`/`psq_st` saves) and the `blr` at
// `0x80063610` confirm the `functions.tsv` extent
// `0x80063270..0x80063614` = **932 bytes**, and this lane follows that extent.
// The 12- and 16-byte neighbours between rows (`0x80063620`, a bare `blr`) are
// separate stubs and are not part of these bodies.
//
// `no_std`; every call is an original callee reached by address.

// ---------------------------------------------------------------------------
// Lane-A constants (all suffixed `_A`)
// ---------------------------------------------------------------------------

/// `0x80064AF0(position, angles, 1)`: SDA-thunk that normalises a three-`f32`
/// position and three-`u16` angle pair in place.
///
/// observed: the 12-byte body is `lwz r12,r13-0x5458; mtspr CTR; bcctr`, i.e.
/// an indirect jump through the callback published at `0x8042A228`; the call
/// site is literal and the target is resolved at run time.
pub(crate) const FN_80064AF0_A: usize = 0x8006_4AF0;

/// `0x801C0BD0(out, x, y, z)`: writes the translation matrix `out` (r3 from the
/// first argument, `x`/`y`/`z` in `f1`/`f2`/`f3`), used by every pose builder
/// in this module.
pub(crate) const FN_PSMTX_TRANS: usize = 0x801C_0BD0;

/// `0x8016EEF0(matrix, angle)` - post-multiplies the Z rotation of `matrix`
/// with the `u16` at `angle`.
pub(crate) const FN_8016EEF0_A: usize = 0x8016_EEF0;

/// `0x8016A170(node, matrix)` - copies the pose matrix into a layout node.
pub(crate) const FN_8016A170_A: usize = 0x8016_A170;

/// `0x8016A150(node, source)` - installs the three-float scale/translation
/// triple of `source` on a layout node.
pub(crate) const FN_8016A150_A: usize = 0x8016_A150;

/// `0x8016A1A0(node, flag)` - sets a layout node's draw state.
pub(crate) const FN_8016A1A0_A: usize = 0x8016_A1A0;

/// `0x80064F50(this, mask) -> i32` - the class' terrain/track step. Returns
/// non-zero when the step consumed the frame; `mask` is always `0` here.
pub(crate) const FN_80064F50_A: usize = 0x8006_4F50;

/// `0x80064D10(this, flag)` - switches the actor to its "falling/held" branch:
/// calls `0x80162510(this)` and sets bit `3` of `*(this + 0x34C)` plus the
/// `300` countdown at `*(this + 0x350)` when `flag != 0`.
pub(crate) const FN_80064D10_A: usize = 0x8006_4D10;

/// `0x80355E10`: the argument handed to model-context slot `+0x18` by
/// [`da_spin_child_base_set_parent_info_3960`].
///
/// `// unknown:` the object sits in BSS, so the image carries no bytes for it;
/// it is passed by address only.
pub(crate) const DAT_80355E10_A: usize = 0x8035_5E10;

/// `0x8042BAD8` (`r2 - 0x75A8`): the `f32` angle unit `0.00390625` (`1/256`).
///
/// observed: the word in `work/dol/main.elf` is `0x3B800000`. It converts the
/// signed 16-bit angle (`0x10000` per turn) into the 256-units-per-turn
/// argument of the two trig helpers.
pub(crate) const F32_ANGLE_UNIT_8042BAD8_A: usize = 0x8042_BAD8;

/// `0x802EF318`: `f32[3]` = `{8.0, 8.0, 16.0}`, the cap offset selected by the
/// mode word `+0x640`.
///
/// observed: the three words in `work/dol/main.elf` are `0x41000000`,
/// `0x41000000` and `0x41800000`. The original indexes it without a bounds
/// check, exactly as reproduced.
pub(crate) const W211A_CAP_OFFSET_TABLE_802EF318_A: usize = 0x802E_F318;

/// Offset of the class vtable pointer: this actor family stores it at `+0x60`,
/// so a class slot is `(*(this + 0x60))[slot](this)`, not `(*(this))[slot]`.
pub(crate) const W211A_CLASS_VTABLE: usize = 0x60;

/// Model context (`+0x394`) whose first word is that context's vtable, used by
/// [`da_spin_child_base_set_parent_info_3960`] and [`da_spin_child_base_execute`].
pub(crate) const W211A_MODEL_CONTEXT: usize = 0x394;

/// Main model adapter at `+0x3B4`.
pub(crate) const W211A_MAIN_MODEL: usize = 0x3B4;

/// First of the 32 part adapters at `+0x3C0`, stride `0xC`.
pub(crate) const W211A_PART_BASE: usize = 0x3C0;

/// Cap model adapter at `+0x540`.
pub(crate) const W211A_CAP_MODEL: usize = 0x540;

/// Pose matrix at `+0x7C` (12 `f32`).
pub(crate) const W211A_POSE: usize = 0x7C;

/// Scale triple at `+0xDC..+0xE4` handed to `0x8016A150`.
pub(crate) const W211A_SCALE: usize = 0xDC;

// ---------------------------------------------------------------------------
// Lane-A helpers
// ---------------------------------------------------------------------------

/// Calls `f32, f32, f32, u32` at `addr` (`f1..f3` and `r3`).
///
/// Used for `0x801C0BD0`, whose first integer argument is the destination
/// matrix and whose three float arguments are the translation.
///
/// # Safety
/// `addr` must be a live function with that ABI.
#[inline]
pub(crate) unsafe fn w211a_call_3f_1u(addr: usize, f: f32, g: f32, h: f32, a: u32) -> u32 {
    #[cfg(feature = "guest-memory")]
    {
        platform::call_registers(addr, &[a], &[f64::from(f), f64::from(g), f64::from(h)])
            .expect("guest call (3 floats, 1 word)")
            .r3
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let function: extern "C" fn(f32, f32, f32, u32) -> u32 = core::mem::transmute(addr);
        function(f, g, h, a)
    }
}

/// Dispatches class vtable slot `slot` of `object`: `(*(object + 0x60))[slot]`.
///
/// # Safety
/// `object + 0x60` must hold a live vtable pointer and `slot` must name a
/// method taking `(object)`.
#[inline]
pub(crate) unsafe fn w211a_class_slot(object: usize, slot: usize) -> u32 {
    let vtable = platform::read_u32(object + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
    let method = platform::read_u32(vtable + slot) as usize;
    platform::call1(method, object as u32)
}

/// Places one model of the body: adjust the position/angle pair, build the
/// `+0x7C` pose matrix, apply the Z angle, hand the matrix and the `+0xDC`
/// scale triple to the adapter, then run the adapter's `+0x14` virtual.
///
/// This is the seven-call tail [`draw_80063270`] repeats for the main model,
/// every part and the cap.
///
/// # Arguments
/// - `this`: actor that owns the pose matrix, the first two angles and the
///   scale triple.
/// - `model`: adapter pointer (`+0x3B4`, `+0x3C0 + i*0xC` or `+0x540`).
/// - `x`, `y`, `z`: position for this sample.
/// - `angle_z`: third rotation component (`+0x650`, `+0x104` or `+0x652`).
///
/// # Safety
/// `this` must be a live actor and `model` a live adapter. The angle triple is
/// re-read after `0x80064AF0`, which may rewrite it in place.
pub(crate) unsafe fn w211a_bind_part(
    this: usize,
    model: usize,
    x: f32,
    y: f32,
    z: f32,
    angle_z: u16,
) {
    let mut position = crate::platform::GuestLocal::new( [x, y, z]);
    let mut angles = crate::platform::GuestLocal::new( [
        (DBaseActor::at(this as usize).angle().x() as u16),
        (DBaseActor::at(this as usize).angle().y() as u16),
        angle_z,
    ]);

    platform::call3(
        FN_80064AF0_A,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );

    w211a_call_3f_1u(
        FN_PSMTX_TRANS,
        position[0],
        position[1],
        position[2],
        (this + W211A_POSE) as u32,
    );

    // observed: the third angle is read back *after* the adjust call, which is
    // why the original reloads the stack halfword instead of the field.
    let mut third = crate::platform::GuestLocal::new( [angles[2]]);
    platform::call2(
        FN_8016EEF0_A,
        (this + W211A_POSE) as u32,
        third.as_mut_ptr() as u32,
    );

    platform::call2(FN_8016A170_A, model as u32, (this + W211A_POSE) as u32);
    platform::call2(FN_8016A150_A, model as u32, (this + W211A_SCALE) as u32);
    platform::call2(FN_8016A1A0_A, model as u32, 0);

    let vtable = platform::read_u32(model) as usize;
    let method = ActUnkW211aBindPartVtableView::at(vtable).unk_14() as usize;
    platform::call1(method, model as u32);
}

// ===========================================================================
// Wave 211, lane B - the `0x80063F20..0x80064540` player-actor lifecycle
// cluster.
//
// Ten bodies that sit between the character-select bridge (`0x80063E00`) and
// the `0x80064600` leaves: the two pointer-to-member forwarders at `+0x18` and
// `+0x24`, the key/step initialiser with its ping-pong driver, the actor
// constructor and its two-argument destructor, the three-hop
// `0x8006C8A0 -> 0x8006C570 -> 0x80161DA0` branch thunk, the `+0x366`
// one-shot teardown gate, the mode-2 frame hook and the "may step" predicate.
//
// SDA constants were re-read from `work/dol/main.elf` (`r2 = 0x80433080`,
// `r13 = 0x8042F680`); the resolved values are quoted at each definition.
// Every export was cross-checked against the raw instructions in
// `work/dol/main.elf`; where the decompiler's inequality differs from the
// `fcmpo`/`cror` pair in the image the instruction stream wins (see
// [`execute_80064030`]).
// ===========================================================================

/// `0x80309F6C` - the `daPlBase_c`-shaped vtable word installed at `+0x60` by
/// the constructor and re-installed by the destructor.
///
/// `// inferred:` a vtable base, because `+0x60` is read back as a vtable by
/// [`d_actor_pre_execute_800643f0`] (`+0x64`) and [`d_actor_pre_draw_80064540`] (`+0x60`), and because the
/// destructor stores it immediately before running the teardown calls.
pub(crate) const DAT_80309F6C_B: usize = 0x8030_9F6C;

/// `0x80064F50` - `(actor, mode) -> non-zero if the collision flag is set`.
///
/// `// observed:` every caller in `src/` passes a small mode (`0`, `2`, `4`)
/// and tests the result; the address is `0x8006_4F50` and this lane's only use
/// is the `mode = 0` probe of [`execute_80064030`].
pub(crate) const FN_80064F50_B: usize = 0x8006_4F50;

/// `0x8006C6D0` - base-class constructor hook, called with the actor in `r3`
/// before the vtable word is stored.
pub(crate) const FN_8006C6D0_B: usize = 0x8006_C6D0;

/// `0x8006CF40` - parent initialiser of the animation object at `+0x1EC`.
pub(crate) const FN_8006CF40_B: usize = 0x8006_CF40;

/// `0x8006CFA0` - `(object, -1)` release of the animation object at `+0x1EC`.
pub(crate) const FN_8006CFA0_B: usize = 0x8006_CFA0;

/// `0x8006C7F0` - `(actor, 0)` unlink of the actor from the scene graph.
pub(crate) const FN_8006C7F0_B: usize = 0x8006_C7F0;

/// `0x8006C8F0` - "the actor still owns a live animation" predicate.
pub(crate) const FN_8006C8F0_B: usize = 0x8006_C8F0;

/// `0x8006C980` - `(actor, mode)` frame hook that every mode ends with.
pub(crate) const FN_8006C980_B: usize = 0x8006_C980;

/// `0x800646E0` - `(actor, 0)` reset of the per-actor effect/state tables; the
/// constructor calls it between the scalar clears and the size block.
pub(crate) const FN_800646E0_B: usize = 0x8006_46E0;

/// `0x8006C9F0` - "the actor may still act this frame" predicate.
pub(crate) const FN_8006C9F0_B: usize = 0x8006_C9F0;

/// `0x8008C200` - constructor of the effect record at `+0x148`.
pub(crate) const FN_8008C200_B: usize = 0x8008_C200;

/// `0x8008C260` - `(record, -1)` release of the effect record at `+0x148`.
pub(crate) const FN_8008C260_B: usize = 0x8008_C260;

/// `0x8008C380` - `(record)` teardown of the effect record at `+0x148`.
pub(crate) const FN_8008C380_B: usize = 0x8008_C380;

/// `0x8008C2C0` - `(record)` per-frame reset of the effect record at `+0x148`.
pub(crate) const FN_8008C2C0_B: usize = 0x8008_C2C0;

/// `0x8008E770` - `(model, out) -> u8`: attaches a model and reports the
/// resulting attach flag, stored at `+0x349`.
pub(crate) const FN_8008E770_B: usize = 0x8008_E770;

/// `0x80069240` - `(manager, owner-word)` notification used by mode 2 when the
/// `+0x120` flag word has bit 3 set.
pub(crate) const FN_80069240_B: usize = 0x8006_9240;

/// `0x80161DA0` - the two-argument handler the `0x8006C8A0` thunk chain ends
/// at (see [`d_actor_post_create`]).
pub(crate) const FN_80161DA0_B: usize = 0x8016_1DA0;

/// `0x8042BB28` (`r2 - 0x7558`) - `1.0f`, the initial `+0x140` value.
pub(crate) const F32_ONE_8042BB28_B: usize = 0x8042_BB28;

/// `0x8042BB2C` (`r2 - 0x7554`) - `0.0f`, the cleared `+0x318..+0x334`,
/// `+0x310` and `+0x314` words.
pub(crate) const F32_ZERO_8042BB2C_B: usize = 0x8042_BB2C;

/// `0x8042BB08` (`r2 - 0x7578`) - `80.0f`, stored at `+0x328`.
pub(crate) const F32_EIGHTY_8042BB08_B: usize = 0x8042_BB08;

/// `0x8042BB0C` (`r2 - 0x7574`) - `256.0f`, stored at `+0x32C`.
pub(crate) const F32_256_8042BB0C_B: usize = 0x8042_BB0C;

/// `0x8042BB10` (`r2 - 0x7570`) - `128.0f`, stored at `+0x330`.
pub(crate) const F32_128_8042BB10_B: usize = 0x8042_BB10;

/// `0x8042BB14` (`r2 - 0x756C`) - `128.0f`, stored at `+0x334`.
pub(crate) const F32_128_8042BB14_B: usize = 0x8042_BB14;

/// `0x8042BB30` (`r2 - 0x7550`) - `256.0f`, stored at `+0x338`/`+0x33C`.
pub(crate) const F32_256_8042BB30_B: usize = 0x8042_BB30;

/// `0x8042BB34` (`r2 - 0x754C`) - `80.0f`, stored at `+0x340`/`+0x344`.
pub(crate) const F32_EIGHTY_8042BB34_B: usize = 0x8042_BB34;

/// `0x8042BAF8` (`r2 - 0x7588`) - `0.5f`, the four-bit step scale of
/// [`init_80063f80`].
pub(crate) const F32_HALF_8042BAF8_B: usize = 0x8042_BAF8;

/// `0x8042BAFC` (`r2 - 0x7584`) - `16.0f`, the four-bit key scale of
/// [`init_80063f80`].
pub(crate) const F32_SIXTEEN_8042BAFC_B: usize = 0x8042_BAFC;

/// `0x80429D10` (`r13 - 0x5970`) - `u8` copied into `+0x38F`, `+0x1E8`,
/// `+0x2D8` and `+0x30E`. `// inferred:` a global "player body size" selector.
pub(crate) const U8_80429D10_B: usize = 0x8042_9D10;

/// `0x80429CFA` (`r13 - 0x5986`) - `u8` participation mask tested against
/// `+0x38E` by [`d_actor_pre_execute_800643f0`].
pub(crate) const U8_80429CFA_B: usize = 0x8042_9CFA;

/// `0x80429CFB` (`r13 - 0x5985`) - `u8` player-index mask tested by
/// [`d_actor_pre_draw_80064540`].
pub(crate) const U8_80429CFB_B: usize = 0x8042_9CFB;

/// `0x80429D50` (`r13 - 0x5930`) - the effect/notification manager handed to
/// `0x80069240`. `// inferred:` manager singleton.
pub(crate) const PTR_80429D50_B: usize = 0x8042_9D50;

/// `0x8042A1C8` (`r13 - 0x54B8`) - pointer to the header whose `+0x120E` byte
/// selects the record of [`d_actor_ctor`].
pub(crate) const PTR_8042A1C8_B: usize = 0x8042_A1C8;

/// `0x80429E98` (`r13 - 0x57E8`) - base of the `0x3B0`-byte record array
/// indexed by the `+0x120E` byte.
pub(crate) const PTR_80429E98_B: usize = 0x8042_9E98;

/// `1 << n` as the PowerPC `slw` computes it: zero for any count above `31`.
///
/// # Safety
/// Pure arithmetic; no memory is touched.
pub(crate) unsafe fn w211b_shift_one(bit: u8) -> u32 {
    if bit >= 32 {
        0
    } else {
        1u32 << bit
    }
}

// ===========================================================================
// Wave 211 - lane C. The `0x80064600..0x80064A30` cluster: the spawn tag byte,
// the object-kind setter, and the two installed "find the nearest actor" /
// "compare two measurements" policies.
//
// Three SDA globals and two three-entry pointer tables carry the two policies.
// `0x80064B10` installs a policy triple for a mode byte (it forwards to the
// same-shape installer `0x80101BC0` first, then to `0x80064720` and
// `0x80064A10`), and `0x80064B00`/`0x80064A30`/`0x80064790`/`0x800647A0` are
// fetched through the installed words. The per-mode tables read from the image:
//
// | mode | `0x802EF328` (find) | `0x802EF334` (compare) |
// |---|---|---|
// | `0` | `0x800647A0` (this lane) | `0x80064A40` (`f1 < f2`) |
// | `1` | `0x80064880` | `0x80064A50` |
// | `2` | `0x80064880` | `0x80064A50` |
//
// All ten bodies were checked against the prologue and the closing `blr`; every
// real extent equals the `functions.tsv` size, so no size is a prologue
// artefact here. Two of them are 12-byte tail jumps (`bcctr` through an SDA
// word) and one is an 8-byte `stb`/`blr` leaf.
//
// `r13 = 0x8042F680` and `r2 = 0x80433080` are the module's documented bases,
// so `r13 - 0x5970`/`- 0x5984`/`- 0x5980` are `0x80429D10`/`0x80429CFC`/
// `0x80429D00`, and `lfs f31,0xffff8ab8(r2)` is `r2 - 0x7548` = `0x8042BB38`. The three SDA words sit in
// the same record as the already-defined flag byte `0x80429CF8`
// ([`BYTE_FLAGS_80429CF8`]): byte at `+0`, word at `+4`, word at `+8`.
// ===========================================================================

// ---------------------------------------------------------------------------
// Wave-211 lane-C SDA globals, tables and out-of-lane callees.
// ---------------------------------------------------------------------------

/// SDA byte at `0x80429D10` (`r13 - 0x5970`): a one-byte tag that the spawn
/// helpers below store immediately before they create an actor.
///
/// The only reader in the image is `0x80064274` inside the actor constructor,
/// which copies it into the new actor's `+0x38F`, `+0x1E8`, `+0x2D8` and
/// `+0x30E` bytes. `// inferred:` the four fields are per-actor colour/team-like
/// tags, so the byte is a "default tag latched for the next actor".
pub(crate) const SPAWN_TAG_BYTE_80429D10: usize = 0x8042_9D10;

/// SDA word at `0x80429CFC` (`r13 - 0x5984`): the active "find" policy, a
/// function pointer called as `(out2, origin2) -> actor`.
pub(crate) const FIND_POLICY_80429CFC: usize = 0x8042_9CFC;

/// SDA word at `0x80429D00` (`r13 - 0x5980`): the active "compare" policy, a
/// function pointer called with two floats in `f1`/`f2`.
pub(crate) const COMPARE_POLICY_80429D00: usize = 0x8042_9D00;

/// Three-entry pointer table at `0x802EF328`, read by [`d_actor_set_search_near_player_func`]:
/// `0x800647A0`, `0x80064880`, `0x80064880`.
pub(crate) const FIND_POLICY_TABLE_802EF328: usize = 0x802E_F328;

/// Three-entry pointer table at `0x802EF334`, read by [`d_actor_set_get_trg_to_src_dir_func`]:
/// `0x80064A40`, `0x80064A50`, `0x80064A50`.
pub(crate) const COMPARE_POLICY_TABLE_802EF334: usize = 0x802E_F334;

/// `f32` at `0x8042BB38` (`r2 - 0x7548`; the 16-bit offset 0x8AB8 is signed): read once by
/// [`d_actor_search_near_player_normal`] as the seed for its nearest-actor search.
///
/// A `.sdata2` constant, 1.0e9: the best squared distance before any player
/// has been looked at.
pub(crate) const SEARCH_START_DISTANCE_8042BB38: usize = 0x8042_BB38;

/// `0x8006CA80(arg1..arg4) -> actor` - the four-argument spawn. Its export is
/// `0x8006CA70(arg3, arg4)`, `0x8006C500(sda u16, 0)`, then
/// `0x80162B00(arg1, id, arg2, 2)`; the caller keeps the final `r3`.
pub(crate) const FN_8006CA80_C: usize = 0x8006_CA80;

/// `0x8006CBA0(arg1..arg5) -> actor` - the five-argument spawn:
/// `0x8006CA70(arg4, arg5)` then `0x80162B00(arg1, arg2, arg3, 2)`.
pub(crate) const FN_8006CBA0_C: usize = 0x8006_CBA0;

/// Calls a `(f32, f32) -> u32` routine through its address.
///
/// # Original
/// Host-side helper; models the FPR-argument relay of [`d_actor_get_trg_to_src_dir_main`], whose
/// callees (`0x80064A40`, `0x80064A50`) read `f1`/`f2` and return in `r3`.
///
/// # Safety
/// `addr` must be the entry point of an `f32, f32 -> u32` routine.
///
/// # Confidence
/// high - both callee exports take their two operands in FPRs and return a
/// GPR.
#[inline]
pub(crate) unsafe fn wave211c_call_f32x2(addr: usize, a: f32, b: f32) -> u32 {
    let f = crate::platform::guest_fn!(addr, fn(f32, f32) -> u32);
    f(a, b)
}

// ===========================================================================
// Wave 211, lane D - the `0x80064A50..0x80064F50` collision-dispatch cluster.
//
// Ten bodies from the region that sits between the sound/sequence-player code
// and the gameplay actor. The region is a small "hit-region" service:
//
// * `0x80064AF0` is an indirect *tail jump* through the SDA function word at
//   `0x8042A228`; `0x80064B00` is the four-byte installer that points that word
//   at one entry of the table `0x802F4A18` (`0x80101BE0`, `0x80101BE0`,
//   `0x80101BF0` - i.e. mode 0/1 select the empty `blr` stub and mode 2 selects
//   the real object push-out routine). Every caller in the image jumps there
//   with three argument registers, so the wrapper is modelled with three.
// * `0x80064BD0`/`BE0`/`BF0`/`C00` are eight-byte tail jumps that forward a
//   handle and `0` to the four handle-broadcast walkers `0x800B4170`,
//   `0x800B3F50`, `0x800B42B0` and `0x800B4050`.
// * `0x80064D10` writes the "just got hit" pair: bit `0x08`/clear-bit-`0` of
//   the byte at `+0x34C` and the frame counter `300` at `+0x350`.
// * `0x80064DA0` is the region probe (two `fcmpo` band tests against the owner's
//   half-extents at `+0x330`/`+0x334`), `0x80064F50` the caller that combines
//   it with a second box test, and `0x80064A50` a signed angle-difference gate
//   over the wrapped angle routine `0x80101AA0`.
//
// Nothing here touches the sequence-player table, the four-slot manager or any
// of the actor fields the rest of `game::player` covers; the objects are the
// gameplay actor (`+0xAC` position, `+0x330`/`+0x334` half-extents, `+0x349`
// owner id, `+0x36C` mode, `+0x390` hit flag) plus the stage-record table
// `0x80429E98` indexed through the local-player byte at `+0x120E`.
// ===========================================================================

// ---------------------------------------------------------------------------
// Callees and data used only by this lane (called by absolute address).
// ---------------------------------------------------------------------------

/// `0x80101AA0` - wrap an angle into the current stage's rotation range.
///
/// `// inferred:` the callee reads the global `0x80429DD0` and the stage record
/// `0x80429E98 + 0x120E * 0x3B0`, then adds/subtracts the step it gets from
/// `0x800789A0`/`0x80078B40` up to 30 times until the value lies inside the
/// range. It takes `(object, angle)` and returns the adjusted angle in `f1`.
pub(crate) const FN_80101AA0_D: usize = 0x8010_1AA0;

/// `0x80101BC0` - install the collision backend: `*(r13 - 0x5458) = table[i]`.
///
/// `// observed:` five instructions, `lis`/`rlwinm`/`addi`/`lwzx`/`stw`, with the
/// table at `0x802F4A18` and the SDA word at `0x8042ABA8`.
pub(crate) const FN_80101BC0_D: usize = 0x8010_1BC0;

/// SDA word `0x8042A228` (`r13 - 0x5458`): the currently installed backend.
pub(crate) const FN_BACKEND_8042A228_D: usize = 0x8042_A228;

/// `0x802F4A18` - three backend pointers read by [`FN_80101BC0_D`].
pub(crate) const FN_BACKEND_TABLE_802F4A18_D: usize = 0x802F_4A18;

/// `0x8008E410` - resolve one hit shape for `owner` from a stage record.
///
/// `// inferred:` the callee reads the 32-bit table index at `record + 0x9C`,
/// dispatches through it, matches the byte at `shape + 0x0C` against the owner
/// id and returns the shape pointer (`0` when nothing matched).
pub(crate) const FN_HIT_SHAPE_8008E410_D: usize = 0x8008_E410;

/// `0x80070CA0` - animation flag bits `0x00018000` of `*(u32 *)(anim + 0x88)`.
pub(crate) const FN_ANIM_FLAGS_80070CA0_D: usize = 0x8007_0CA0;

/// `0x800B4170` / `0x800B3F50` / `0x800B42B0` / `0x800B4050` - the four
/// handle-broadcast walkers. Each takes `(handle, flag)` and calls
/// `0x80164C50` for every entry of its own SDA list group.
pub(crate) const FN_HANDLE_WALK_A_800B4170_D: usize = 0x800B_4170;
pub(crate) const FN_HANDLE_WALK_B_800B3F50_D: usize = 0x800B_3F50;
pub(crate) const FN_HANDLE_WALK_C_800B42B0_D: usize = 0x800B_42B0;
pub(crate) const FN_HANDLE_WALK_D_800B4050_D: usize = 0x800B_4050;

/// `f32 0.5` at `0x8042BB3C` (`r2 - 0x7544`): the hit-box scale.
pub(crate) const W211_HALF_8042BB3C_D: f32 = 0.5;
/// `f32 2.0` at `0x8042BB40` (`r2 - 0x7540`): the region-thickness scale.
pub(crate) const W211_TWO_8042BB40_D: f32 = 2.0;

/// Distance between two stage records addressed by the `+0x120E` index.
pub(crate) const W211_STAGE_RECORD_STRIDE_D: usize = 0x3B0;

// ===========================================================================
// Wave 211, lane E - ten `0x80065080..0x80065FC0` bodies of the gameplay
// player. All ten sit in the `0x8006xxxx` actor/slot bucket between the
// already-translated `0x80060xxx` group and `0x80065520`.
// ===========================================================================

/// Per-slot target record table at `0x8042A320` (`r13 - 0x5360`).
///
/// The slots are `0x23C` bytes apart; the player accessors here read the byte
/// at `+0x381`. `0x800B3600`/`0x800B3750` take the same base from the same SDA
/// cell, so this is the table those two helpers register into.
pub(crate) const TABLE_8042A320_E: usize = 0x8042_A320;

/// Sound/effect manager handle at `0x80429D5C` (`r13 - 0x5924`).
///
/// The same cell is the first argument of `0x80197F00` in
/// [`crate::game::bases::da_kokoopa_ball_initialize_state_move`], which documents that helper as
/// "plays an effect/sound id with a position".
pub(crate) const SOUND_HANDLE_80429D5C_E: usize = 0x8042_9D5C;

/// Nine-word cue-id table at `0x80355E40` in BSS.
///
/// [`d_actor_slide_combo_se`] seeds it once with `0x196..0x19C, 0x19C, 0x19C` and then
/// indexes it with the clamped cue index.
pub(crate) const CUE_TABLE_80355E40_E: usize = 0x8035_5E40;

/// BSS byte at `0x80429D29` (`r13 - 0x5957`): "cue-id table is seeded".
pub(crate) const CUE_READY_80429D29_E: usize = 0x8042_9D29;

/// Calls a `f32 -> f32` helper by absolute address.
///
/// `0x80101AA0` is the absolute-value routine (see the `FN_80101AA0`
/// documentation in `src/game/enemies.rs`); the caller here passes the value in
/// `f1` and reads the result from `f1`.
#[inline]
pub(crate) unsafe fn f32_of_f32_E(addr: usize, value: f32) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(f32) -> f32);
    function(value)
}

/// Runs the two-rectangle overlap test `0x800B3100` over four `f32[3]` blocks.
///
/// `0x800B3100` only reads `param_1[0..2]`/`param_2[0..2]` and
/// `param_3[0..2]`/`param_4[0..2]`, i.e. the `(x, y)` corners of two boxes, and
/// returns `1` when they overlap. Both call sites in [`d_actor_carry_fukidashi_check`] also load
/// `f1 = 0.0` before the call; the callee never reads `f1`, so it is passed
/// only to keep the register picture identical.
///
/// # Safety
/// All four pointers must be readable for three `f32` values.
#[inline]
pub(crate) unsafe fn rect_overlap_E(min_a: usize, max_a: usize, min_b: usize, max_b: usize) -> u32 {
    let function = crate::platform::guest_fn!(0x800B_3100usize, fn(f32, u32, u32, u32, u32) -> u32);
    function(
        0.0,
        min_a as u32,
        max_a as u32,
        min_b as u32,
        max_b as u32,
    )
}

// ===========================================================================
// Wave 211, lane F: the effect-record list, its releasers, the stage-id and
// angle queries, and the `0x193` burst spawner, `0x80066120..0x80066740`
// ===========================================================================
//
// Ten bodies from the small effect bookkeeping cluster that sits between the
// dokan model actor (`0x80062600..0x800631FC`) and the actor spawn helper
// `0x80064610`. The cluster owns three adjacent SDA globals:
//
// | global | bias | role |
// |---|---|---|
// | `0x80429D28` | `r13 - 0x5958` | `u8` kind of the last `0x193` burst |
// | `0x80429D38` | `r13 - 0x5948` | head of the `0x28`-byte record list |
// | `0x80429D40` | `r13 - 0x5940` | word read as the angle source by `0x800665D0` |
//
// | address | Rust function | role |
// |---|---|---|
// | `0x80066120` | [`hash_d824959_f_6_ac811_a5`] | allocate and push one `0x28`-byte record |
// | `0x800661C0` | [`d_actor_group_id_mng_process`] | find a matching record, else create one |
// | `0x800663E0` | [`d_actor_mng_c_floor_entry_info_dtor`] | `(ptr, count)` releaser: free when `count > 0` |
// | `0x80066420` | [`d_actor_mng_dtor`] | clear the `+0x48` container, reset the angle source |
// | `0x80066490` | [`d_actor_mng_actor_info_all_clear`] | reset the `0x8006xxxx` effect object |
// | `0x800664F0` | [`d_actor_mng_get_env_light_no`] | `u16` stage id for the active player slot |
// | `0x80066540` | [`d_actor_mng_env_all_water_check`] | predicate: stage id is `2` |
// | `0x80066570` | [`d_actor_mng_env_obake_check`] | predicate: stage id is `12` |
// | `0x800665D0` | [`d_actor_mng_get_obj_bg_zpos`] | 32-entry angle ramp, advances on read |
// | `0x80066630` | [`d_actor_mng_create_up_coin`] | spawn `count` type-`0x193` actors along x |
//
// `functions.tsv` (`main-gb`, canonical for the lane checker) reports
// 160/84/64/112/96/80/44/44/84/272 bytes. Every size was re-checked against the
// prologue and the `blr`: `0x800661BC`, `0x80066210`, `0x8006641C`,
// `0x8006648C`, `0x800664EC`, `0x8006653C`, `0x80066568`, `0x80066598`,
// `0x80066620`, `0x8006673C`. Nine are exact. The one exception is
// `0x800661C0`, whose 84 bytes end on the tail branch `b 0x80066120` at
// `0x80066210`; the `blr` at `0x80066214` is unreachable and followed by two
// zero words, so the real instruction extent still matches the 84 bytes in the
// table. Note that the *older* `work/ghidra/main/export/functions.tsv` lists
// `0x80066630` as 28 bytes; that is a split artefact. The function runs to its
// `blr` at `0x8006673C` and the next entry starts at `0x80066740`, i.e. 272
// bytes, which is what the canonical table and the `# Original` line use.
//
// All SDA bases are the module's usual `r2 = 0x80433080` and
// `r13 = 0x8042F680`. `no_std`; every call is an original callee reached by
// address, and constants already in this module are reused.

// ---------------------------------------------------------------------------
// Callees and data outside this lane (called/read by address; not translated
// here). Names already established in this module are reused where they exist.
// ---------------------------------------------------------------------------

/// `0x802B9210` - fixed-size allocator, `(size) -> ptr` (or `0`).
pub(crate) const ALLOC_802B9210_F: usize = 0x802B_9210;

/// `0x80160FE0` - list push: `(head_address, node)`. `// inferred:` the callee
/// links `node` into the singly-linked list whose head word lives at
/// `head_address`; [`d_actor_group_id_mng_process`] walks exactly that list.
pub(crate) const FN_ADD_LAST_LINE_NODE: usize = 0x8016_0FE0;

/// `0x80066820` - part of the reset sequence of [`d_actor_mng_actor_info_all_clear`]. `// unknown:`
/// not translated in this pass.
pub(crate) const FN_80066820_F: usize = 0x8006_6820;

/// `0x800DBE30` - second half of the same reset sequence. `// unknown:` not
/// translated in this pass.
pub(crate) const FN_800DBE30_F: usize = 0x800D_BE30;

/// `0x8008E6B0` - `(stage_record, variant_byte) -> u16` stage/scene id.
///
/// `// observed:` `crate::game::bases` documents the same callee as the 16-bit
/// scene id indexed by `[0x8042A1C8] + 0x120E` and the variant byte `+0x120F`.
pub(crate) const SCENE_ID_8008E6B0_F: usize = 0x8008_E6B0;

/// `0x80101AA0` - `f32 -> f32` transform of an x coordinate.
///
/// `// observed:` `crate::game::bases::waki_keronpa_point_in_stage_rect_807485d0` passes only the coordinate
/// in `f1`; the callee overwrites `r3` before reading it, so `r3` is not an
/// input here. The export of [`d_actor_mng_create_up_coin`] shows the same shape.
pub(crate) const XFORM_80101AA0_F: usize = 0x8010_1AA0;

/// `0x80429D38` (`r13 - 0x5948`) - head word of the `0x28`-byte record list.
pub(crate) const RECORD_LIST_80429D38_F: usize = 0x8042_9D38;

/// `0x80429D28` (`r13 - 0x5958`) - `u8` stored by [`d_actor_mng_create_up_coin`]: the kind of
/// the burst it just spawned. `// inferred:` a "last spawn kind" latch.
pub(crate) const BURST_KIND_80429D28_F: usize = 0x8042_9D28;

/// `0x8042BB94` (`r2 - 0x74EC`) - image `-8000.0f`, the `+0x44` seed of
/// [`d_actor_mng_actor_info_all_clear`]. `// inferred:` a "not placed yet" sentinel height.
pub(crate) const INIT_8042BB94_F: usize = 0x8042_BB94;

/// `0x8042BB98` (`r2 - 0x74E8`) - image `400.0f`, the `mode != 1` ramp base of
/// [`d_actor_mng_get_obj_bg_zpos`].
pub(crate) const ANGLE_BASE_8042BB98_F: usize = 0x8042_BB98;

/// `0x8042BB9C` (`r2 - 0x74E4`) - image `-3100.0f`, the `mode == 1` ramp base.
pub(crate) const ANGLE_ALT_8042BB9C_F: usize = 0x8042_BB9C;

/// `0x8042BBA0` (`r2 - 0x74E0`) - image `8.0f`, the per-step decrement of
/// [`d_actor_mng_get_obj_bg_zpos`] and the x nudge of [`d_actor_mng_create_up_coin`].
pub(crate) const STEP_8042BBA0_F: usize = 0x8042_BBA0;

/// `0x8042BBB0` (`r2 - 0x74D0`) - image `500.0f`, the z handed to the burst
/// when its kind is `0`.
pub(crate) const BURST_Z_A_8042BBB0_F: usize = 0x8042_BBB0;

/// `0x8042BBB4` (`r2 - 0x74CC`) - image `-3000.0f`, the z for every other kind.
pub(crate) const BURST_Z_B_8042BBB4_F: usize = 0x8042_BBB4;

// ---------------------------------------------------------------------------
// 0x800660C0 - drain the 0x28-byte record list
// ---------------------------------------------------------------------------

/// Frees every record in the list at `0x80429D38` and unlinks it.
///
/// In plain English: walk the record list through `+0x04`, take the payload
/// pointer from `+0x08`, and for every non-null payload unlink it from the
/// anchor `0x80429D38` with `0x80160F60` and free it. It is the drain that
/// pairs with [`clear_global_pair_80429d38_80066360`]'s head clear and [`hash_d824959_f_6_ac811_a5`]'s push.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800660C0`.
/// - Extent: `0x800660C0..0x80066120` (96 bytes, 24 words), ending at the
///   `blr` at `0x8006611C`; the record pusher [`hash_d824959_f_6_ac811_a5`] follows.
/// - Reach: no `b`/`bl` and no data word in the main image; `d_basesNP` calls
///   it from `0x807B7A1C` and `0x807B7A38`.
/// - Observed: `9421FFF0 stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `stw r31,0xC(r1)`; `stw r30,8(r1)`; `83CDA6B8 lwz r30,-0x5948(r13)`;
///   `b 0x80066100`; loop `lwz r31,8(r30)` / `lwz r30,4(r30)` /
///   `cmpi cr0,r31,0` / `41820018 bc 12,2` (`beq`, null payload skipped) /
///   `mr r4,r31` / `386DA6B8 addi r3,r13,-22856` (the anchor address
///   `0x80429D38`, passed by value) / `bl 0x80160F60` / `mr r3,r31` /
///   `bl 0x802B9280`; test `cmpi cr0,r30,0` / `4082FFD8 bc 4,2` (`bne`, next
///   node); epilogue.
/// - Evidence: `work/wave284/e_dis.txt`, `work/wave284/e_refs.txt`.
///
/// # Arguments
/// None; the head is `0x80429D38` and the records are self-describing.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One unlink and one free per non-null payload.
///
/// # Safety
/// Every `+0x04`/`+0x08` word must be readable and every payload a live
/// `0x28`-byte allocation.
///
/// # Confidence
/// high - the walk direction, the anchor-by-address argument, the null guard
/// and both calls are literal; the record size is taken from
/// [`hash_d824959_f_6_ac811_a5`].
pub unsafe fn drain_record_list_free_payloads_800660c0() {
    let mut node = platform::read_u32(RECORD_LIST_80429D38_F) as usize;
    while node != 0 {
        let payload = PlUnk80429d38::at(node).unk_8() as usize;
        node = PlUnk80429d38::at(node).unk_4() as usize;
        if payload != 0 {
            platform::call2(
                FN_REMOVE_LINE_NODE,
                RECORD_LIST_80429D38_F as u32,
                payload as u32,
            );
            platform::call1(FN_802B9280_D, payload as u32);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80066120 - allocate and push one record
// ---------------------------------------------------------------------------

/// Allocates a `0x28`-byte record, links it into the list at `0x80429D38`, and
/// copies a `0x1C`-byte parameter block into it.
///
/// Sequence (observed):
/// 1. `0x802B9210(0x28)`; when it returns `0` nothing else happens;
/// 2. the three header words are stamped `+0x00 = 0`, `+0x04 = 0`,
///    `+0x08 = node` (so the payload pointer is the node itself);
/// 3. `0x80160FE0(0x80429D38, node)` pushes the node;
/// 4. the caller's four words are copied to `+0x0C..+0x18`, then
///    `+0x1C = param_3`, byte `+0x20 = param_4`, `+0x24 = param_5`.
///
/// The `bl 0x802DCD74` / `bl 0x802DCDC0` pair at the ends is the outlined
/// save/restore-GPR prologue artefact this module already documents; it is not
/// emitted as a call.
///
/// # Original
/// - Ghidra: `FUN_80066120` at `0x80066120` (160 bytes)
/// - Symbol: `hash_D824959F_6AC811A5`
/// - Evidence: `work/ghidra/main-gb/export/80066120_FUN_80066120.c`
/// - observed: `blr` at `0x800661BC`, so the 160-byte size is the real extent.
///
/// # Arguments
/// - `owner`: not read. The only callers pass the word at `0x80429D40`; the
///   callee overwrites `r3` with the allocation size before reading it.
/// - `block`: pointer to the `0x1C`-byte parameter block that is copied. The
///   export prints it as `extraout_r4` because the decompiler lost the `r27`
///   copy made by `mr r27,r4` at `0x80066134`; the six loads at `0x8006617C`
///   are all `r27`-relative.
/// - `id`: word stored at `+0x1C`; compared by [`d_actor_group_id_mng_process`].
/// - `mode`: byte stored at `+0x20`; compared by [`d_actor_group_id_mng_process`].
/// - `extra`: word stored at `+0x24`; never compared.
///
/// # Returns
/// Nothing. The new node is only reachable through the list.
///
/// # Side effects
/// One heap allocation, one list push, and a `0x1C`-byte copy.
///
/// # Safety
/// `block` must be readable for `0x1C` bytes. The list head and the allocator
/// must be live.
///
/// # Confidence
/// high - every store and the list push are literal; only the *meaning* of the
/// copied block is inferred (a position/key quadruple plus an id, a mode byte
/// and an extra word).
pub unsafe fn hash_d824959_f_6_ac811_a5(owner: u32, block: usize, id: u32, mode: u32, extra: u32) {
    let _ = owner;
    let node = platform::call1(ALLOC_802B9210_F, 0x28) as usize;
    if node == 0 {
        return;
    }
    PlUnk80429d38::at(node).set_unk_0(0);
    PlUnk80429d38::at(node).set_unk_4(0);
    PlUnk80429d38::at(node).set_unk_8(node as u32);
    platform::call2(
        FN_ADD_LAST_LINE_NODE,
        RECORD_LIST_80429D38_F as u32,
        node as u32,
    );
    PlUnk80429d38::at(node).set_unk_c(ActUnk80059030Block::at(block).unk_0());
    PlUnk80429d38::at(node).set_unk_10(ActUnk80059030Block::at(block).unk_4());
    PlUnk80429d38::at(node).set_unk_14(ActUnk80059030Block::at(block).unk_8());
    PlUnk80429d38::at(node).set_unk_18(ActUnk80059030Block::at(block).unk_c());
    PlUnk80429d38::at(node).set_unk_1c(id);
    PlUnk80429d38::at(node).set_unk_20(mode as u8);
    PlUnk80429d38::at(node).set_unk_24(extra);
}

// ===========================================================================
// Wave 212, lane A: the player-availability, effect-slot placement, spawn-run
// and character-pick helpers, `0x80060010..0x80066E9C`
// ===========================================================================
//
// Ten bodies from the gameplay player cluster that sits just after the
// `0x8005Fxxx` slot accessors. They share four SDA globals and one image
// constant table, and none of them touches the sequence-player table at
// `0x803FC990`:
//
// | global | bias | role |
// |---|---|---|
// | `0x80429CA8` | `r13 - 0x59D8` | one presence bit per player slot |
// | `0x80429D10` | `r13 - 0x5970` | spawn tag byte, written by `0x80064610` |
// | `0x80429D40` | `r13 - 0x5940` | character-pick record (byte `+0xD`/`+0xE`/`+0xF`) |
// | `0x80429D60` | `r13 - 0x5920` | effect owner object |
// | `0x80429E00` | `r13 - 0x5880` | scene rectangle object |
// | `0x80429F7C` | `r13 - 0x5704` | per-stage suppression table (stride `0x16`) |
//
// | address | Rust function | role |
// |---|---|---|
// | `0x80060010` | [`da_py_mng_get_item_kinopio_num`] | count the players whose class slot `+0xE0` is set |
// | `0x80064C10` | [`d_actor_set_soft_light_item`] | rebuild one list group and post `6` per entry |
// | `0x80065520` | [`d_actor_search_carry_fukidashi_player`] | nearest unsuppressed player to a position |
// | `0x80066740` | [`d_actor_mng_create_jump_coin`] | spawn `count` type-`0x191` actors, mode `0xC` |
// | `0x800667B0` | [`d_actor_mng_create_block_down_coin`] | the same run with mode `0x6` |
// | `0x80066820` | [`d_actor_mng_floor_entry_buffer_all_clear`] | clear the 32-entry effect-slot array |
// | `0x800668F0` | [`d_actor_mng_floor_entry_buffer_check`] | "a point is inside an occupied slot circle" |
// | `0x800669B0` | [`hash_b4519_b49_edf65_aac`] | "a position is outside the scene rectangle" |
// | `0x80066A40` | [`d_actor_mng_all_enemy_death`] | retire and reward the eligible actors |
// | `0x80066C60` | [`d_actor_mng_soroban_playercheck`] | pick the next character and post two cues |
//
// `functions.tsv` (`main-gb`, canonical for the lane checker) reports
// 116/248/244/108/108/56/188/136/540/572 bytes. Every size was re-checked
// against the prologue and the `blr`, and all ten are exact:
// `0x80060084`, `0x80064D08`, `0x80065614`, `0x800667AC`, `0x8006681C`,
// `0x80066858`, `0x800669AC`, `0x80066A38`, `0x80066C5C`, `0x80066E9C`.
//
// The module's usual bases apply: `r13 = 0x8042F680`, `r2 = 0x80433080`.
// `0x80060010` and the two `0x800667xx` spawners keep the outlined save-stub
// prologues (`bl 0x802DCD68/74`), so their "64-bit return value" in the export
// is just the incoming `r3`/`r4`; the bodies below read the arguments directly.
//
// Two export artefacts are worth naming because they invert a real test:
//
// * `0x80064C10`'s class-descriptor pointer is printed as `&DAT_802f8ff0`, but
//   the literal at `0x80064C54`/`0x80064C58` is `lis 0x8030` + `addi -0x7110`,
//   i.e. `0x80308FF0`.
// * `0x80066A40`'s `(int)uVar10 == 2` test is the *second* incoming register
//   (`cmpi cr0,27,r27,2`), not the first, and its `FUN_800669b0` call forwards
//   the first one (`mr r3,r26`).
// * `0x80066C60`'s `cntlzw`-based test is `count == 1` (or a negative count);
//   Ghidra's `clz >> 5 == 0` rendering names the opposite predicate, while its
//   branch bodies agree with the disassembly.

// ---------------------------------------------------------------------------
// Callees and data used only by this lane, called by absolute address.
// ---------------------------------------------------------------------------

/// `0x80168400` - return the `+0xE8` word of the object reached through
/// `object + 4`'s vtable slot `+8`, or `0` when the type test fails.
pub(crate) const FN_80168400_A: usize = 0x8016_8400;

/// `0x80164C50` - `(list, handle, index)`: rebuild one list group's entry.
pub(crate) const FN_80164C50_A: usize = 0x8016_4C50;

/// `0x8023B8C0` - entry count of a list group (`*(word + 0x30)` biased).
pub(crate) const FN_8023B8C0_A: usize = 0x8023_B8C0;

/// `0x8025C660` - `(out, object, index)`: fill one 13-word group entry view.
pub(crate) const FN_8025C660_A: usize = 0x8025_C660;

/// `0x8025C510` - `(view, mark)` -> the view's `+0x1C` word, or `0`.
pub(crate) const FN_8025C510_A: usize = 0x8025_C510;

/// `0x8023D120` - `(word_address, value)`: store a byte into `*address + 1`.
pub(crate) const FN_8023D120_A: usize = 0x8023_D120;

/// `0x8006CED0` - `(out, object)`: object world position (`+0xAC`/`+0xD0`
/// sums), three floats.
pub(crate) const FN_8006CED0_A: usize = 0x8006_CED0;

/// `0x800B2EE0` - bounded pseudo-random index in `0..count`.
pub(crate) const FN_800B2EE0_A: usize = 0x800B_2EE0;

/// `0x800B3540` - `(position, type, 0xFFFFFFFF, 0)`: queue one spawn effect.
pub(crate) const FN_800B3540_A: usize = 0x800B_3540;

/// `0x800B35B0` - `(position)`: flush the queued spawn effects.
pub(crate) const FN_800B35B0_A: usize = 0x800B_35B0;

/// `0x80162DB0` - `(kind, cursor)` -> the next actor of `kind` at or after
/// `cursor`, or `0`.
pub(crate) const FN_80162DB0_A: usize = 0x8016_2DB0;

/// `0x80308FF0` - class descriptor passed by address to a vtable `+8` type
/// test in [`d_actor_set_soft_light_item`]. (`0x80064C58` is `addi r31,r31,-0x7110`.)
pub(crate) const DAT_80308FF0_A: usize = 0x8030_8FF0;

/// `0x80427910` (`r13 - 0x7D70`) - first list group rebuilt by
/// [`d_actor_set_soft_light_item`].
pub(crate) const SDA_80427910_A: usize = 0x8042_7910;

/// `0x80427918` (`r13 - 0x7D68`) - second list group.
pub(crate) const SDA_80427918_A: usize = 0x8042_7918;

/// `0x802EF340` (`r2 + 0x72C0`) - table of spawn type ids for the
/// `0x800667xx`/`0x80066A40` runs; entry `i + 1` is used for the `i`-th spawn.
pub(crate) const TYPE_TABLE_802EF340_A: usize = 0x802E_F340;

/// `0x802EF368` (`r2 + 0x72E8`) - matching table of score/sound amounts.
pub(crate) const ARG_TABLE_802EF368_A: usize = 0x802E_F368;

/// `0x8042BB38` (`r2 - 0x7548`) - image `1.0e9`, the "no candidate yet"
/// squared-distance seed of [`d_actor_search_carry_fukidashi_player`].
pub(crate) const F32_ONE_E9_8042BB38_A: usize = 0x8042_BB38;

/// `0x8042BBB8` (`r2 - 0x74C8`) - image `0.0f`; the rectangle lower bound of
/// [`hash_b4519_b49_edf65_aac`], the z of the posted position in [`d_actor_mng_soroban_playercheck`], and the
/// clear value of [`d_actor_mng_floor_entry_buffer_all_clear`]'s slot arrays.
pub(crate) const F32_ZERO_8042BBB8_A: usize = 0x8042_BBB8;

// ---------------------------------------------------------------------------
// 0x800669B0 - is a position outside the scene rectangle
// ---------------------------------------------------------------------------

/// Reports whether an object's world position falls outside the scene
/// rectangle.
///
/// The scene object at `0x80429E00` keeps its rectangle as `+0x38`/`+0x3C`
/// (upper-left) and `+0x40`/`+0x44` (lower-right). The x test subtracts `+0x38`
/// and the y test *adds* `+0x3C` with the operands swapped
/// (`fsubs f2,f2,f1`), i.e. `y = scene.+0x3C - position.y`; that sign asymmetry
/// is in the instruction stream and is preserved here.
///
/// # Original
/// - Ghidra: `FUN_800669B0` at `0x800669B0` (136 bytes)
/// - Symbol: `hash_B4519B49_EDF65AAC`
/// - Evidence: `work/ghidra/main-gb/export/800669b0_FUN_800669b0.c`
/// - observed: prologue + three saves, the `blr` at `0x80066A34`; 136 bytes
///   exact.
///
/// # Arguments
/// - `_unused`: `r3`, overwritten with the stack position before the query, so
///   the incoming value is dead. Kept because `r4` is the real input and both
///   callers in the image set a pair.
/// - `object`: the object whose `0x8006CED0` position is tested.
///
/// # Returns
/// `1` when the position is outside the rectangle, `0` when inside.
///
/// # Side effects
/// One position query; no stores.
///
/// # Safety
/// `object` must be a live actor-like object and `0x80429E00` must hold the
/// scene object.
///
/// # Confidence
/// high - the four comparisons, the `0.0f` lower bound (`0x8042BBB8`) and the
/// returned constants are literal; the `F63_32` + `cror` pairs Ghidra folds
/// into the `||` chain are the compiler's strict-compare idiom.
pub unsafe fn hash_b4519_b49_edf65_aac(_unused: u32, object: usize) -> u32 {
    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    platform::call2(
        FN_8006CED0_A,
        position.as_mut_ptr() as u32,
        object as u32,
    );

    let scene = platform::read_u32(W22_SCENE_80429E00) as usize;
    let x = position[0] - DBgParameter::at(scene).x();
    let y = DBgParameter::at(scene).y() - position[1];
    let low = read_f32(F32_ZERO_8042BBB8_A);

    if x < low || DBgParameter::at(scene).width() < x || y < low || DBgParameter::at(scene).height() < y {
        1
    } else {
        0
    }
}

// ===========================================================================
// Wave 212, lane B - the `0x80066EA0..0x80067268` actor-family constructor and
// destructor run, plus the two `0x80377A04` handler getters.
// ===========================================================================
//
// Ten bodies from the block that sits between the slot-selection driver
// `0x80066C60` and the interface-owning actor teardown `0x80067270`. Three
// shapes recur:
//
// * a **selection broadcaster** (`0x80066EA0`) that hands the object's signed
//   "chosen slot" byte to the four 3-byte cursor records at `this` through
//   `0x800DBE80(records, slot)`; `-1` means "nothing chosen".
// * a **scene sweep** (`0x80066EC0`) that destroys every live actor of class
//   `0x19B` and then every remaining class-`2` actor, through virtual slot
//   `+0x5C`.
// * a family of **scalar deleting destructors** (`0x800670A0`, `0x800670E0`,
//   `0x80067140`, `0x800671B0`) and the **constructor** `0x80066FC0` that
//   belongs with them. Each destructor returns `this` unchanged so it can be
//   tail-called from a `delete` expression; `0x800671B0` is the base-class
//   reset that `da_rot_objs_base_destruct` already invokes.
//
// | address | Rust function | role |
// |---|---|---|
// | `0x80066EA0` | [`d_actor_mng_soroban_fuki_execute`] | push the chosen slot (or `-1`) to the four cursors |
// | `0x80066EC0` | [`d_actor_mng_final_update`] | destroy all class-`0x19B` then all other class-`2` actors |
// | `0x80066F70` | [`d_actor_mng_execute`] | selection tick: `0x80066C60` then [`d_actor_mng_soroban_fuki_execute`] |
// | `0x80066FB0` | [`const_s_state_id_if_base_id_gegneric_s_state_id`] | default handler `0x80377A04` |
// | `0x80066FC0` | [`d_actor_state_ctor`] | construct the `+0x394` interface owner |
// | `0x800670A0` | [`s_f_state_fct_d_actor_state_dtor`] | `(this, count)` releaser: free when `count > 0` |
// | `0x800670E0` | [`s_state_mgr_d_actor_state_c_s_state_method_usr_fi_c_s_f_state_fct_c_s_state_id_chk_dtor`] | same, releasing the `+0x18` member first |
// | `0x80067140` | [`s_f_state_mgr_d_actor_state_c_s_state_method_usr_fi_dtor`] | byte-identical twin of `0x800670E0` |
// | `0x800671B0` | [`d_actor_state_dtor`] | base reset: release `+0x3AC`, reset, free |
// | `0x80067260` | [`const_s_state_id_if_base_id_gegneric_multi_s_state_id`] | default handler `0x80377A04` |
//
// `functions.tsv` (`main-gb`, canonical for the lane checker) reports
// 32/176/52/12/156/64/96/100/120/12 bytes. Every size was re-checked against
// the prologue and the `blr`:
//
// * `0x80066EA0` ends on the four-byte tail branch `b 0x800DBE80` at
//   `0x80066EBC`; seven preceding instructions plus that branch are exactly the
//   table's 32 bytes, with no padding.
// * `0x80066EC0`, `0x80066F70`, `0x80066FC0`, `0x800670A0`, `0x800670E0`,
//   `0x80067140` and `0x800671B0` end exactly on their `blr` at `0x80066F6C`,
//   `0x80066FA0`, `0x80067058`, `0x800670DC`, `0x8006713C`, `0x800671A0` and
//   `0x80067224`, i.e. the table sizes are the exact instruction extents. Where
//   padding words follow a `blr` they lie outside the reported size.
// * `0x80066FB0` and `0x80067260` are the two `lis`/`addi`/`blr` getters; the
//   `blr` at `0x80066FB8` / `0x80067268` closes the 12 bytes exactly.
// * `0x800671B0`'s `blr` is at `0x80067224`; `0x80067228..0x8006722C` are
//   padding. (The three bare `blr` words at `0x80067230`, `0x80067240` and
//   `0x80067250` are separate empty stubs and are not part of this body.)
//
// `no_std`; every callee is reached by absolute address, and constants that
// already exist in this module are reused rather than redefined. All immediate
// addresses are written with a 4+4 hex split.
//
// Field note: `+0x0D`/`+0x0E` are the "has a chosen slot" byte and the signed
// chosen-slot byte that `0x80066C60` fills in; `+0x60` is the actor vtable;
// `+0x18` and `+0x394`/`+0x3AC` are the two optional sub-objects.

// ---------------------------------------------------------------------------
// Callees and data outside this lane (called by address; not translated here).
// Names already established in this module are reused where they exist.
// ---------------------------------------------------------------------------

/// `0x800DBE80(records, slot)` - steers a four-entry, 3-byte-stride cursor
/// record array: record `i` is told "you are the selection" when `i == slot`
/// and "you are not" otherwise. `// inferred:` a per-player menu cursor set;
/// the callee body is `for (i = 0; i != 4; i++) 0x800DBD80(records + 3*i, i, slot)`.
pub(crate) const FN_800DBE80_B: usize = 0x800D_BE80;

/// `0x80162DB0(class, previous) -> object` - the second live-object registry
/// walker. Same shape as [`FN_80162D50_E`] but reads through the sibling
/// table `0x80163100`; `previous` is the last result (`0` to start).
pub(crate) const FN_80162DB0_B: usize = 0x8016_2DB0;

/// `0x80066C60()` - the slot-selection driver: it picks a free player index and
/// latches it into `+0x0D`/`+0x0E`, then plays the two selection jingles.
/// Not part of this lane.
pub(crate) const FN_80066C60_B: usize = 0x8006_6C60;

/// `0x8030ECA0` - actor vtable this constructor installs at `+0x60`, replacing
/// the base-class vtable `0x80309F6C` that `0x80064110` writes there.
pub(crate) const VTABLE_8030ECA0_B: u32 = 0x8030_ECA0;

/// `0x8030EDB0` - first interface vtable at `+0x394`. Held only across the
/// two interface builds; the constructor replaces it with
/// [`VTABLE_8030ED80_B`] at the end.
pub(crate) const VTABLE_8030EDB0_B: u32 = 0x8030_EDB0;

/// `0x8030EDE0` - descriptor at `+0x39C`, the third argument of the interface
/// build.
pub(crate) const VTABLE_8030EDE0_B: u32 = 0x8030_EDE0;

/// `0x8030EDF8` - descriptor at `+0x3A0`, the fourth argument of the interface
/// build.
pub(crate) const VTABLE_8030EDF8_B: u32 = 0x8030_EDF8;

/// `0x8030ED80` - the interface vtable the constructor settles on at
/// `+0x394`.
pub(crate) const VTABLE_8030ED80_B: u32 = 0x8030_ED80;

// ---------------------------------------------------------------------------
// 0x80066FB0 - default handler getter
// ---------------------------------------------------------------------------

/// Returns the shared handler address `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_80066FB0` at `0x80066FB0` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_Gegneric<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80066fb0_FUN_80066fb0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`, the same constant every other getter in this module returns
/// (`W92_DEFAULT_HANDLER_80377A04`).
///
/// # Side effects
/// None; `lis` + `addi` + `blr`.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_gegneric_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x800670E0 - releaser that drops the +0x18 member first
// ---------------------------------------------------------------------------

/// Releases the `+0x18` member, then frees `this` when `count > 0`, and
/// returns it unchanged.
///
/// Note that the member is released with a **zero** count:
/// `0x8015F9F0(member, 0)`. That helper itself frees only when its second
/// argument is positive, so this call is a no-op in the shipped binary. The
/// original still tests `this + 0x18 != 0` (always true once `this != 0`); both
/// quirks are reproduced rather than "optimised away", because the destructor
/// is also reached through `delete` expressions whose exact call sequence
/// matters for matching code generation.
///
/// # Original
/// - Ghidra: `FUN_800670E0` at `0x800670E0` (96 bytes)
/// - Symbol: `sStateMgr_c<dActorState_c, sStateMethodUsr_FI_c, sFStateFct_c, sStateIDChk_c>::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/800670e0_FUN_800670e0.c`
///
/// # Arguments
/// - `this`: object to tear down, or `0`.
/// - `count`: free only when greater than zero.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and conditionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object of this family whose `+0x18` is a
/// readable sub-object.
///
/// # Confidence
/// high - the `addic.` tests on `this + 0x18`, the zero second argument and the
/// `cr7` signed count test are all literal.
pub unsafe fn s_state_mgr_d_actor_state_c_s_state_method_usr_fi_c_s_f_state_fct_c_s_state_id_chk_dtor(this: usize, count: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            platform::call2(W72_MEMBER_RELEASE_8015F9F0, (this + 0x18) as u32, 0);
        }
        if count > 0 {
            platform::call1(DEALLOC_802B9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80067140 - twin of 0x800670E0
// ---------------------------------------------------------------------------

/// Second copy of [`s_state_mgr_d_actor_state_c_s_state_method_usr_fi_c_s_f_state_fct_c_s_state_id_chk_dtor`]: release `+0x18`, reset, free when asked.
///
/// The two bodies are instruction-for-instruction identical apart from the
/// extra redundant `cmplwi`/branch pair on `this` that the second copy keeps
/// (`0x80067160` re-tests the `this != 0` result before testing
/// `this + 0x18`). Ghidra folds that pair, and so does this body; the observable
/// behaviour is the same in both.
///
/// # Original
/// - Ghidra: `FUN_80067140` at `0x80067140` (100 bytes)
/// - Symbol: `sFStateMgr_c<dActorState_c, sStateMethodUsr_FI_c>::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/80067140_FUN_80067140.c`
///
/// # Arguments
/// - `this`: object to tear down, or `0`.
/// - `count`: free only when greater than zero.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and conditionally `0x802B9280(this)`.
///
/// # Safety
/// As [`s_state_mgr_d_actor_state_c_s_state_method_usr_fi_c_s_f_state_fct_c_s_state_id_chk_dtor`].
///
/// # Confidence
/// high - the extra branch at `0x80067160` tests the same `cr0` the prologue's
/// `cmpi` produced, so it can never be taken after the `this != 0` guard.
pub unsafe fn s_f_state_mgr_d_actor_state_c_s_state_method_usr_fi_dtor(this: usize, count: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            platform::call2(W72_MEMBER_RELEASE_8015F9F0, (this + 0x18) as u32, 0);
        }
        if count > 0 {
            platform::call1(DEALLOC_802B9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80067260 - default handler getter (second copy)
// ---------------------------------------------------------------------------

/// Returns the shared handler address `0x80377A04`.
///
/// Byte-identical to [`const_s_state_id_if_base_id_gegneric_s_state_id`]; the compiler emitted it once per translation
/// unit that needs the constant.
///
/// # Original
/// - Ghidra: `FUN_80067260` at `0x80067260` (12 bytes)
/// - Symbol: `const sStateIDIf_c& baseID_GegnericMulti<sStateID_c>()`
/// - Evidence: `work/ghidra/main-gb/export/80067260_FUN_80067260.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; `lis` + `addi` + `blr`.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the whole body is `return &DAT_80377a04`.
pub unsafe fn const_s_state_id_if_base_id_gegneric_multi_s_state_id() -> usize {
    W92_DEFAULT_HANDLER_80377A04
}

// ---------------------------------------------------------------------------
// 0x80067830 - static registration of two state descriptors
// ---------------------------------------------------------------------------

/// Nine-word source block for the first descriptor (`dActorState_c`).
pub(crate) const W212C_STATE_WORDS_8030EE90: usize = 0x8030_EE90;
/// Nine-word source block for the second descriptor (`dActorMultiState_c`).
pub(crate) const W212C_STATE_WORDS_8030EEB4: usize = 0x8030_EEB4;
/// Tag word passed to `0x8015F7C0` for the first descriptor.
pub(crate) const W212C_TAG_8030EED8: usize = 0x8030_EED8;
/// Tag word passed to `0x8015F7C0` for the second descriptor.
pub(crate) const W212C_TAG_8030EEF8: usize = 0x8030_EEF8;
/// Vtable stored in the first descriptor's first word; its `+0x08` slot is
/// `0x80067A80`.
pub(crate) const W212C_VTABLE_8030EF8C: usize = 0x8030_EF8C;
/// Vtable stored in the second descriptor's first word; its `+0x08` slot is
/// `0x80067B40`.
pub(crate) const W212C_VTABLE_8030EF24: usize = 0x8030_EF24;
/// First state descriptor in BSS.
pub(crate) const W212C_DESCRIPTOR_80355E74: usize = 0x8035_5E74;
/// Second state descriptor in BSS.
pub(crate) const W212C_DESCRIPTOR_80355EB4: usize = 0x8035_5EB4;
/// `0x8015F7C0` - install the class pointer, tag and a fresh serial number.
pub(crate) const W212C_INIT_8015F7C0: usize = 0x8015_F7C0;
/// `0x802DC780` - prepend a 12-byte node `{next, callback, argument}`.
pub(crate) const W212C_REGISTRY_802DC780: usize = 0x802D_C780;
/// `0x80066FB0` - `lis`/`addi` getter returning `0x80377A04`.
pub(crate) const W212C_FACTORY_80066FB0: usize = 0x8006_6FB0;
/// `0x80067260` - the same getter, used for the second descriptor.
pub(crate) const W212C_FACTORY_80067260: usize = 0x8006_7260;
/// Callback registered for the first descriptor (see [`s_f_state_virtual_id_d_actor_state_dtor`]).
pub(crate) const W212C_CALLBACK_80067A80: usize = 0x8006_7A80;
/// Callback registered for the second descriptor (`0x80067B40`, untranslated).
pub(crate) const W212C_CALLBACK_80067B40: usize = 0x8006_7B40;

/// Builds and registers the two `dActorState_c` / `dActorMultiState_c` state
/// descriptors at `0x80355E74` and `0x80355EB4`.
///
/// For each descriptor the body:
/// 1. copies the nine-word block at `0x8030EE90` (respectively `0x8030EEB4`)
///    through a nine-word stack staging area - the loads all happen before any
///    call, so the snapshot is taken once;
/// 2. calls the factory getter (`0x80066FB0` / `0x80067260`, both return
///    `0x80377A04`);
/// 3. calls `0x8015F7C0(descriptor, tag)` to install the class pointer, the tag
///    word and a monotonically increasing serial number in `+0x00/+0x04/+0x08`
///    (the class pointer is then overwritten by the vtable in step 4);
/// 4. writes the nine snapshot words into `descriptor + 0x0C .. +0x2C` in
///    **reversed row order** - source rows `2`, `1`, `0`, i.e. indices
///    `[6,7,8]`, `[3,4,5]`, `[0,1,2]` - covers the vtable pointer with
///    `0x8030EF8C` / `0x8030EF24`, and stores the factory result at
///    `descriptor + 0x30`;
/// 5. prepends `{descriptor - 0x0C, callback, descriptor}` to the registry list
///    with `0x802DC780`.
///
/// # Original
/// - Ghidra: `FUN_80067830` at `0x80067830` (492 bytes)
/// - Symbol: `__sinit_\d_actor_state_cpp`
/// - Evidence: `work/ghidra/main-gb/export/80067830_FUN_80067830.c`
/// - Prologue 0x78 bytes (`stwu r1,-0x70` plus the `0x802DCD74` save stub),
///   `blr` at `0x80067A18`; real extent 0x1EC = 492 bytes.
///
/// # Arguments
/// None; the body reads no incoming register.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two descriptors and links two registry nodes into the list headed
/// by `[r13 - 0x46A8]` (`0x802DC780` does the push).
///
/// # Safety
/// The two nine-word source blocks and both descriptors must be mapped and
/// writable; the registry head must be initialised.
///
/// # Confidence
/// high - every load, store and call site is literal. The descriptor fields are
/// written with absolute addresses because the source is a fixed-BSS image.
/// Ghidra's `_DAT_8030eed4` warning is the unaligned tail of the second source
/// block (`0x8030EEB4 + 0x20`); the raw words are loaded singly, not as a
/// single 64-bit access.
///
/// # Observed data
/// Read from `work/dol/main.elf`:
///
/// | source | nine words | after the row reversal |
/// |---|---|---|
/// | `0x8030EE90` | `0,0xDC,0x60, 0,0xD8,0x60, 0,0xD4,0x60` | rows `0xD4`, `0xD8`, `0xDC` |
/// | `0x8030EEB4` | `0,0xE0,0x60, 0,0xDC,0x60, 0,0xD8,0x60` | rows `0xD8`, `0xDC`, `0xE0` |
///
/// So the reversal turns each descending offset table into an ascending one.
/// `0x8030EED8` and `0x8030EEF8` are the NUL-terminated strings
/// `"dActorState_c::StateID_Gegneric"` and
/// `"dActorMultiState_c::StateID_Gegneric"` (the misspelling is in the image).
/// Both `0x8030EF8C` and `0x8030EF24` are vtables in `.data` whose `+0x08` slot
/// holds the callback this function registers (`0x80067A80` / `0x80067B40`).
pub unsafe fn sinit_d_actor_state_cpp() {
    // Descriptor 1: dActorState_c at 0x80355E74.
    let first = [
        platform::read_u32(W212C_STATE_WORDS_8030EE90),
        platform::read_u32(W212C_STATE_WORDS_8030EE90 + 0x04),
        platform::read_u32(W212C_STATE_WORDS_8030EE90 + 0x08),
        platform::read_u32(W212C_STATE_WORDS_8030EE90 + 0x0C),
        platform::read_u32(W212C_STATE_WORDS_8030EE90 + 0x10),
        platform::read_u32(W212C_STATE_WORDS_8030EE90 + 0x14),
        platform::read_u32(W212C_STATE_WORDS_8030EE90 + 0x18),
        platform::read_u32(W212C_STATE_WORDS_8030EE90 + 0x1C),
        platform::read_u32(W212C_STATE_WORDS_8030EE90 + 0x20),
    ];
    let first_factory = call0_u32(W212C_FACTORY_80066FB0);
    // observed 0x800678b8: `addi r3,r30,12` with `r30 = 0x80355E68`, i.e. the
    // descriptor base `0x80355E74` itself - `0x8015F7C0` writes `+0x00/+0x04/
    // +0x08` of that pointer, so `+0x04` must end up holding the tag word.
    platform::call2(
        W212C_INIT_8015F7C0,
        W212C_DESCRIPTOR_80355E74 as u32,
        W212C_TAG_8030EED8 as u32,
    );
    platform::write_u32(W212C_DESCRIPTOR_80355E74 + 0x0C, first[6]);
    platform::write_u32(W212C_DESCRIPTOR_80355E74 + 0x10, first[7]);
    platform::write_u32(W212C_DESCRIPTOR_80355E74 + 0x14, first[8]);
    platform::write_u32(W212C_DESCRIPTOR_80355E74 + 0x18, first[3]);
    platform::write_u32(W212C_DESCRIPTOR_80355E74 + 0x1C, first[4]);
    platform::write_u32(W212C_DESCRIPTOR_80355E74 + 0x20, first[5]);
    platform::write_u32(W212C_DESCRIPTOR_80355E74 + 0x24, first[0]);
    platform::write_u32(W212C_DESCRIPTOR_80355E74 + 0x28, first[1]);
    platform::write_u32(W212C_DESCRIPTOR_80355E74 + 0x2C, first[2]);
    platform::write_u32(W212C_DESCRIPTOR_80355E74, W212C_VTABLE_8030EF8C as u32);
    platform::write_u32(W212C_DESCRIPTOR_80355E74 + 0x30, first_factory);
    platform::call3(
        W212C_REGISTRY_802DC780,
        W212C_DESCRIPTOR_80355E74 as u32,
        W212C_CALLBACK_80067A80 as u32,
        (W212C_DESCRIPTOR_80355E74 - 0x0C) as u32,
    );

    // Descriptor 2: dActorMultiState_c at 0x80355EB4.
    let second = [
        platform::read_u32(W212C_STATE_WORDS_8030EEB4),
        platform::read_u32(W212C_STATE_WORDS_8030EEB4 + 0x04),
        platform::read_u32(W212C_STATE_WORDS_8030EEB4 + 0x08),
        platform::read_u32(W212C_STATE_WORDS_8030EEB4 + 0x0C),
        platform::read_u32(W212C_STATE_WORDS_8030EEB4 + 0x10),
        platform::read_u32(W212C_STATE_WORDS_8030EEB4 + 0x14),
        platform::read_u32(W212C_STATE_WORDS_8030EEB4 + 0x18),
        platform::read_u32(W212C_STATE_WORDS_8030EEB4 + 0x1C),
        platform::read_u32(W212C_STATE_WORDS_8030EEB4 + 0x20),
    ];
    let second_factory = call0_u32(W212C_FACTORY_80067260);
    // observed 0x80067990: `addi r3,r30,76` with `r30 = 0x80355E68`, i.e. the
    // second descriptor base `0x80355EB4` itself, not `+0x0C`.
    platform::call2(
        W212C_INIT_8015F7C0,
        W212C_DESCRIPTOR_80355EB4 as u32,
        W212C_TAG_8030EEF8 as u32,
    );
    platform::write_u32(W212C_DESCRIPTOR_80355EB4 + 0x0C, second[6]);
    platform::write_u32(W212C_DESCRIPTOR_80355EB4 + 0x10, second[7]);
    platform::write_u32(W212C_DESCRIPTOR_80355EB4 + 0x14, second[8]);
    platform::write_u32(W212C_DESCRIPTOR_80355EB4 + 0x18, second[3]);
    platform::write_u32(W212C_DESCRIPTOR_80355EB4 + 0x1C, second[4]);
    platform::write_u32(W212C_DESCRIPTOR_80355EB4 + 0x20, second[5]);
    platform::write_u32(W212C_DESCRIPTOR_80355EB4 + 0x24, second[0]);
    platform::write_u32(W212C_DESCRIPTOR_80355EB4 + 0x28, second[1]);
    platform::write_u32(W212C_DESCRIPTOR_80355EB4 + 0x2C, second[2]);
    platform::write_u32(W212C_DESCRIPTOR_80355EB4, W212C_VTABLE_8030EF24 as u32);
    platform::write_u32(W212C_DESCRIPTOR_80355EB4 + 0x30, second_factory);
    platform::call3(
        W212C_REGISTRY_802DC780,
        W212C_DESCRIPTOR_80355EB4 as u32,
        W212C_CALLBACK_80067B40 as u32,
        (W212C_DESCRIPTOR_80355EB4 - 0x0C) as u32,
    );
}

// ===========================================================================
// Wave 212, lane D - the release / `+0x30` chain / interval cluster
// `0x80067B40..0x80068310`
// ===========================================================================
//
// Ten bodies that sit between the character-mesh name/suffix helpers of
// `0x80067F20` and the collision query `0x80068320`:
//
// * `0x80067B40` - null- and count-guarded release of a resource handle;
// * `0x80067C80` / `0x80067E40` - the five-deep `+0x30` chain walkers that
//   recurse into themselves;
// * `0x80067D60` - the same walker, but it recurses into the *other* walker and
//   then hands the result to `0x8015F930` (a "get at `+0x08`" accessor);
// * `0x80067F20` - compare the text after the last `':'` of two names;
// * `0x80068070` / `0x800680A0` - the same-layer, same-interval predicate and
//   its 4-byte tail-branch thunk;
// * `0x80068290` - `u16` membership test against the `0x802EF388` id list;
// * `0x800682F0` - forward a tagged block to the record-list matcher
//   [`d_actor_group_id_mng_process`];
// * `0x80068310` - "top byte of a word is zero" test.
//
// The walkers and the name comparator are twins of the wave-210 lane D bodies
// [`s_f_state_virtual_id_c_da_light_base_c_super_id`] and [`s_f_state_id_c_da_light_base_c_is_same_name`]; the callee constants already defined by
// that lane (`FN_8015F800_D`, `FN_802B9280_D`, `FN_802E1C40_D`,
// `FN_802E1AB4_D`) are reused rather than redefined.
//
// `functions.tsv` (`main-gb`, canonical for the lane checker) reports
// 92/224/220/224/136/44/4/84/24/16 bytes. Every size was re-checked against
// the prologue and the `blr`/tail branch: `0x80067B98`, `0x80067D5C`,
// `0x80067E38`, `0x80067F1C`, `0x80067FA4`, `0x80068098`, (tail `b` at
// `0x800680A0`), `0x800682E0`, (tail `b` at `0x80068304`), `0x8006831C`. Nine
// are the table size minus the 4-byte alignment pad, `0x800682F0` is exactly
// 24 bytes of instructions, and `0x800680A0` is a literal 4-byte `b`.
//
// SDA bases are the module's usual `r13 = 0x8042F680` and
// `r2 = 0x80433080`. `0x800682F0` is the only body that reads SDA, at
// `r13 - 0x5950` = `0x80429D30`; that word holds the shared `0x300`-byte
// context block published by the boot/alloc path (it is also aliased by
// `0x8042A1DC`, see `src/game/bases.rs`).

// ---------------------------------------------------------------------------
// Callees and data outside this lane (called/read by address; not translated
// here). Names already established in this module are reused.
// ---------------------------------------------------------------------------

/// `0x8015F930` - returns the word at `object + 0x08`.
///
/// `// observed:` the export is literally `return *(u32 *)(param_1 + 8)`.
pub(crate) const FN_8015F930_D: usize = 0x8015_F930;

/// `0x802EF388` - `u16` id list `{0x00A3, 0x00A2, 0x00A5, 0x00A4, 0xFFFF}`.
///
/// `// observed:` the five halfwords were read from `work/dol/main.elf`; the
/// `0xFFFF` entry terminates the scan in [`hash_35_adaaa0_b52_b635_e`].
pub(crate) const DAT_802EF388_D: usize = 0x802E_F388;

/// `0x80429D30` (`r13 - 0x5950`) - the shared `0x300`-byte context block.
///
/// `// inferred:` the allocator path stores the block here (and aliases it at
/// `0x8042A1DC`), and [`hash_e8_f9_a8_b8_172_e2_cfb`] passes the word to the record matcher as
/// the `owner` argument. The record matcher forwards it but never reads it.
pub(crate) const OWNER_80429D30_D: usize = 0x8042_9D30;

// ---------------------------------------------------------------------------
// 0x80068290 - `u16` membership test against the 0x802EF388 id list
// ---------------------------------------------------------------------------

/// Reports whether the `u16` at `id` appears in the `0x802EF388` id list.
///
/// The list is `{0x00A3, 0x00A2, 0x00A5, 0x00A4, 0xFFFF}` (`// observed:`
/// bytes read from the image); the scan stops at the matching entry or at the
/// `0xFFFF` terminator, and the result is "the stopped-on entry is not the
/// terminator". The `lh`/`lhzx` pair makes both the list entry and `*id`
/// unsigned halfwords.
///
/// # Original
/// - Ghidra: FUN_80068290 at 0x80068290 (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80068290_FUN_80068290.c`
///
/// # Arguments
/// - `_context`: dead first argument (`r3` is replaced by the table base).
/// - `id`: address of the `u16` to look up.
///
/// # Returns
/// `1` when the id is one of the four list entries, else `0`.
///
/// # Side effects
/// Reads the list from `0x802EF388` and the halfword at `id`.
///
/// # Confidence
/// high - the list base `0x802EF388`, the `<<1` index scaling, the `0xFFFF`
/// terminator test and both exits are literal. No prologue; `blr` at
/// `0x800682E0` (real body 80 bytes; 84 in `functions.tsv` with the pad).
pub unsafe fn hash_35_adaaa0_b52_b635_e(_context: u32, id: usize) -> u32 {
    let mut index = 0usize;
    loop {
        let entry = platform::read_u16(DAT_802EF388_D + index * 2);
        if entry == 0xFFFF || ActUnkHash35Adaaa0B52B635EId::at(id).unk_0() == entry {
            break;
        }
        index += 1;
    }
    let entry = platform::read_u16(DAT_802EF388_D + index * 2);
    if entry != 0xFFFF {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x800682F0 - forward a tagged block to the record-list matcher
// ---------------------------------------------------------------------------

/// Tail-calls [`d_actor_group_id_mng_process`] with the shared context block as the `owner`
/// argument and the high byte of `block + 8` as the record id.
///
/// The instruction stream is five loads/moves and a `b 0x800661C0`:
///
/// ```text
/// r0 = *(u32 *)(block + 8);  r7 = param_4;  r3 = *(u32 *)0x80429D30;
/// r6 = param_3;              r5 = r0 >> 24; tail-call 0x800661C0
/// ```
///
/// so the callee sees `(owner, block, (*(u32 *)(block + 8)) >> 24, param_3,
/// param_4)`. The `>> 24` is the `rlwinm r5,r0,8,24,31` at `0x80068300`,
/// which keeps the top byte of the word and zero-extends it.
///
/// # Original
/// - Ghidra: FUN_800682f0 at 0x800682F0 (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800682f0_FUN_800682f0.c`
///
/// # Arguments
/// - `_context`: dead first argument (`r3` is replaced by the SDA load).
/// - `block`: parameter block; only the word at `+0x08` is read here.
/// - `arg3`, `arg4`: forwarded unchanged as the matcher's `mode` and `extra`.
///
/// # Returns
/// Nothing; [`d_actor_group_id_mng_process`] is `void` and reached by a tail branch.
///
/// # Confidence
/// high - the SDA bias `r13 - 0x5950` resolves to `0x80429D30` with the
/// module's `r13 = 0x8042F680`, and the argument permutation is literal. The
/// function is exactly six instructions (`0x800682F0..0x80068307`), which is
/// the 24 bytes in `functions.tsv`; there is no `blr` because the last
/// instruction is `b 0x800661C0` at `0x80068304`.
pub unsafe fn hash_e8_f9_a8_b8_172_e2_cfb(_context: u32, block: usize, arg3: u32, arg4: u32) {
    let id = ActUnkHashE8F9A8B8172E2CfbBlock::at(block).unk_8() >> 24;
    let owner = platform::read_u32(OWNER_80429D30_D);
    d_actor_group_id_mng_process(owner, block, id, arg3, arg4);
}

// ===========================================================================
// Wave 212, lane E - the `0x80068320..0x80068D6C` grid-culling cluster.
//
// All ten bodies below read their SDA pointers through `r13 = 0x8042F680`
// (observed at `0x80004248`) and their float gaps through `r2 = 0x80433080`
// (observed at `0x8000423c`). The five SDA objects are the ones this module
// already names: the scene at `0x80429E00`, the four-player array at
// `0x8042A1C8`, the `0x3B0`-byte stage records at `0x80429E98`, the flags word
// at `0x80429F80` and the world object at `0x80429DD0`.
// ===========================================================================

/// `0x80068070` - interval test used by both sweep routines.
///
/// Returns `1` iff `a == b`, `d <= f` and `c <= e` (see the calls below); the
/// first argument is unused. It has a one-instruction tail thunk at
/// `0x800680A0`, which the y-axis calls of [`hash_c924485_f_049_a9795`] enter.
pub(crate) const FN_80068070_E: usize = 0x8006_8070;

/// `0x80068290` - membership test of `entry[0]` in the `i16` table
/// `0x802EF388`.
pub(crate) const FN_80068290_E: usize = 0x8006_8290;

/// `0x800682f0` - forwards `(r13-0x5950 object, entry, entry[8] >> 24, slot,
/// index)` to `0x800661c0`.
pub(crate) const FN_800682F0_E: usize = 0x8006_82F0;

/// `0x80068310` - `(word >> 24) == 0` as `u32` (a `cntlzw`/`rlwinm` pair).
pub(crate) const FN_80068310_E: usize = 0x8006_8310;

/// `0x80068850` - the per-slot actor-list sweep below.
pub(crate) const FN_80068850_E: usize = 0x8006_8850;

/// `0x80068de0` - mark one entry visible: computes the frame constant and
/// writes the actor's byte mask. Untranslated here.
pub(crate) const FN_80068DE0_E: usize = 0x8006_8DE0;

/// `0x8008e800` - scans the record array at `+0x2C` (`+0x9C` entries, stride
/// `0x18`) and returns the byte at the matching entry's `+0x0C`.
pub(crate) const FN_8008E800_E: usize = 0x8008_E800;

/// `0x8030A040` - 40-byte (`0x28`) actor-grid entry table. Uses the `u16`
/// fields at `+0x1C..+0x24` and the words at `+0x0C..+0x18`.
pub(crate) const TABLE_8030A040_E: usize = 0x8030_A040;

/// `0x8042BBC0` - `1900.0f`, first getter's base.
pub(crate) const F32_1900_8042BBC0_E: usize = 0x8042_BBC0;

/// `0x8042BBC4` - `16.0f`, the step shared by the first two getters.
pub(crate) const F32_16_8042BBC4_E: usize = 0x8042_BBC4;

/// `0x8042BBD0` - `-2500.0f`, second getter's base.
pub(crate) const F32_NEG2500_8042BBD0_E: usize = 0x8042_BBD0;

/// `0x8042BBD4` - `400.0f`, third getter's base.
pub(crate) const F32_400_8042BBD4_E: usize = 0x8042_BBD4;

/// `0x8042BBD8` - `8.0f`, third getter's step.
pub(crate) const F32_8_8042BBD8_E: usize = 0x8042_BBD8;

// ---------------------------------------------------------------------------
// 0x80068320 - sweep one flagged entry array against the scene grid
// ---------------------------------------------------------------------------

/// Walks `count` 16-byte entries and, for every entry whose flag byte has bit
/// 0 clear, decides whether the actor it names intersects the scene rectangle
/// derived from the scene object's four floats, then hands the survivors to
/// `0x80068DE0`.
///
/// The scene rectangle is expressed in 16-unit grid cells around the player:
/// `x` spans `(x0-0x20)>>4 .. (x0+x1+0x30)>>4`, `y` spans
/// `(y0-0x10)>>4 .. (y0+y1+0x20)>>4` where `y0 = -(int)scene[0x3C]`. Both
/// midpoints (`x_center`, `y_center`) and half-extents are folded in once, and
/// the final overlap test is the pair of `abs` comparisons
/// `|e14 + x_half + (e20+e22)/2| >= |x_center - (entry[2] + e0C)|` and
/// `|e18 + y_half + (e1C+e1E)/2| >= |y_center - (entry[4] - e10)|`.
///
/// `mode == 0` reports a hit when either axis interval matches (`0x80068070`
/// with the flag word at `entry+8`, plus the `0x8008E800` name byte when that
/// word is not yet tagged); `mode != 0` reports a hit from the entry flag
/// alone. The `entry[0x24] & 2` fast path skips the rectangle test entirely.
///
/// # Original
/// - Ghidra: `FUN_80068320` at `0x80068320` (768 bytes)
/// - Symbol: `hash_93D74123_01BF25BA`
/// - Evidence: `work/ghidra/main-gb/export/80068320_FUN_80068320.c`
/// - observed: prologue at `0x80068320`, `blr` at `0x8006861C`, next entry at
///   `0x80068620` - the 768-byte `main-gb` size is the real extent.
/// - observed: `lwz r3,0xffffa780(r13)` (scene), `lwz r27,0xffffab48(r13)`
///   (player array), `lwz r3,0xffffa818(r13)` (stage records), the four
///   `lfs`/`fctiwz` pairs, and `bl 0x80068de0` at `0x800685EC`.
///
/// # Arguments
/// - `player`: gameplay player object; `+0xBCB` is only written by the
///   sibling [`d_actor_create_mng_map_actor_scrool_create_check`], not read here.
/// - `entry`: first of `count` 16-byte records: `u16 index` at `+0x00`,
///   `u16` at `+0x02`, `u16` at `+0x04`, word at `+0x08`.
/// - `out`: `u16` stride-2 scratch array handed to `0x80068DE0`; it is only
///   forwarded, never touched here.
/// - `flags`: one byte per record; bit 0 set means "skip this record".
/// - `count`: number of records, compared with `!=`.
/// - `mode`: selects the flag path as described above.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x80068290`, `0x800682F0`, `0x8008E800` and `0x80068DE0` once per
/// surviving record.
///
/// # Safety
/// `entry` must allow `count` 16-byte reads, `flags` `count` bytes, `out`
/// `count` `u16`s; the SDA pointers must be live and the table index
/// (`entry[0]`) must stay inside the 40-byte table.
///
/// # Confidence
/// medium - every offset, shift, constant and branch is literal; the role
/// names ("grid cell", "half extent") are inferred from the arithmetic and the
/// consumers, and `0x80068DE0` / `0x8008E800` are not translated here.
pub unsafe fn hash_93_d74123_01_bf25_ba(
    player: usize,
    entry: usize,
    out: usize,
    flags: usize,
    count: i32,
    mode: i32,
) {
    if count == 0 || entry == 0 {
        return;
    }
    let scene = platform::read_u32(W22_SCENE_80429E00) as usize;
    let players = platform::read_u32(PLAYER_ARRAY_8042A1C8) as usize;
    let slot_index = DScStage::at(players).unk_120e();
    let slot_tag = DScStage::at(players).unk_120f();

    // observed: four `lfs` + `fctiwz` pairs at 0x8006836C..0x80068390.
    let x0 = DBgParameter::at(scene).x() as i32;
    let x1 = DBgParameter::at(scene).width() as i32;
    let y0 = -(DBgParameter::at(scene).y() as i32);
    let y1 = DBgParameter::at(scene).height() as i32;

    // observed: 0x800683B8..0x800683FC, `srawi ...,4` pair folded into these.
    let x_half = (x1 + 0x70) >> 1;
    let y_half = (y1 + 0x50) >> 1;
    let x_center = (x0 - 0x30) + x_half;
    let y_center = (y0 - 0x20) + y_half;

    let table = platform::read_u32(W18_STAGE_TABLE_80429E98) as usize;
    let mut record = table.wrapping_add(slot_index as usize * 0x3B0);
    if (PlUnkRecord3b0::at(record as usize).unk_2c()) as i32 == 0 {
        record = 0;
    }

    let mut index: i32 = 0;
    let mut entry_ptr = entry;
    let mut flag_ptr = flags;
    let mut out_ptr = out;
    while index != count {
        if ActUnk80059030FlagPtr::at(flag_ptr as usize).unk_0() & 1 == 0 {
            let entry_index = ActUnk80059030EntryPtr::at(entry_ptr as usize).unk_0() as usize;
            let grid = TABLE_8030A040_E + entry_index * 0x28;
            let grid_flags = platform::read_u16(grid + 0x24);

            let mut early_hit = false; // Ghidra `bVar7`
            let mut matched = false; // Ghidra `bVar6`
            if mode == 0 {
                let mut deferred = false; // Ghidra `bVar5`
                if grid_flags & 0x10 == 0 {
                    if platform::call2(FN_80068290_E, player as u32, entry_ptr as u32) != 0 {
                        early_hit = true;
                    }
                } else if platform::call2(
                    FN_80068310_E,
                    player as u32,
                    ActUnk80059030EntryPtr::at(entry_ptr as usize).unk_8(),
                ) == 0
                {
                    platform::call4(
                        FN_800682F0_E,
                        player as u32,
                        entry_ptr as u32,
                        slot_index as u32,
                        index as u32,
                    );
                    deferred = true;
                }
                if !deferred {
                    // observed: four `sth` at 0x800684A8..0x800684D4, the last
                    // two being `(i32 entry[0x14|0x18] << 1) as u16`.
                    let mut probe = crate::platform::GuestLocal::new( [0u16; 4]);
                    probe[0] = ActUnk80059030EntryPtr::at(entry_ptr as usize).unk_2();
                    probe[1] = ActUnk80059030EntryPtr::at(entry_ptr as usize).unk_4();
                    probe[2] = (platform::read_i32(grid + 0x14) << 1) as u16;
                    probe[3] = (platform::read_i32(grid + 0x18) << 1) as u16;
                    let name = platform::call2(
                        FN_8008E800_E,
                        record as u32,
                        probe.as_mut_ptr() as u32,
                    ) as u8;
                    if slot_tag == name {
                        matched = true;
                    }
                }
            } else if grid_flags & 0x10 == 0 {
                matched = true;
            } else if platform::call2(
                FN_80068310_E,
                player as u32,
                ActUnk80059030EntryPtr::at(entry_ptr as usize).unk_8(),
            ) != 0
            {
                matched = true;
            }

            if !early_hit && matched {
                if grid_flags & 2 != 0 {
                    early_hit = true;
                } else {
                    // observed: 0x80068540..0x800685C8.
                    let e0c = platform::read_i32(grid + 0x0C);
                    let e10 = platform::read_i32(grid + 0x10);
                    let e14 = platform::read_i32(grid + 0x14);
                    let e18 = platform::read_i32(grid + 0x18);
                    let v1 = platform::read_u16(grid + 0x1C) as i32;
                    let v2 = platform::read_u16(grid + 0x1E) as i32;
                    let v3 = platform::read_u16(grid + 0x20) as i32;
                    let v4 = platform::read_u16(grid + 0x22) as i32;
                    let first = (((v3 + v4) >> 1) + x_half + e14).wrapping_abs();
                    let second = (x_center
                        - (ActUnk80059030EntryPtr::at(entry_ptr as usize).unk_2() as i32 + e0c))
                        .wrapping_abs();
                    if second <= first {
                        let third = (y_half + e18 + ((v1 + v2) >> 1)).wrapping_abs();
                        let fourth = (y_center
                            - (ActUnk80059030EntryPtr::at(entry_ptr as usize).unk_4() as i32 - e10))
                            .wrapping_abs();
                        if fourth <= third {
                            early_hit = true;
                        }
                    }
                }
            }

            if early_hit {
                platform::call6(
                    FN_80068DE0_E,
                    player as u32,
                    entry_ptr as u32,
                    grid as u32,
                    flag_ptr as u32,
                    out_ptr as u32,
                    slot_tag as u32,
                );
            }
        }
        entry_ptr += 0x10;
        flag_ptr += 1;
        out_ptr += 2;
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x80068850 - sweep the slot's list against the pinned rectangle
// ---------------------------------------------------------------------------

/// Walks the current slot's `0xB0` actor-list (`+0x1B0` entries, 16 bytes each)
/// and marks every actor that touches the rectangle described by the 8-word
/// block.
///
/// For each list entry the routine converts the actor's `u16` centre at `+0x02`
/// and `+0x04` into grid-cell edges using the table fields at `+0x0C..+0x22`,
/// picks the near or far edge per axis from block words 6/7, and then:
/// * `mode == 0` - two interval tests (`0x80068070`), one per axis, both of
///   which must fail for the actor to be skipped;
/// * `mode != 0` - only the axis whose pinned cell equals the actor's cell is
///   tested, and a direction of `+1` suppresses the test.
///
/// The `entry[0x24] & 0x10` fast path asks `0x80068310` about the actor word at
/// `+0x08`: when that word's top byte is zero the actor is skipped outright.
///
/// # Original
/// - Ghidra: `FUN_80068850` at `0x80068850` (844 bytes)
/// - Symbol: `hash_C924485F_049A9795`
/// - Evidence: `work/ghidra/main-gb/export/80068850_FUN_80068850.c`
/// - observed: prologue at `0x80068850`, `blr` at `0x80068B98`; the padding at
///   `0x80068B9C` precedes `0x80068BA0`, so the real extent is 844 bytes and
///   the `main-gb` size is exact.
/// - observed: the `0xB0`/`0x1B0`/`0x2B0` record offsets derive from
///   `stage + slot*0x3B0 + tag*4`; the per-actor `+0x28` table cells and the
///   `bl 0x800680A0` thunk (a `b 0x80068070`) at `0x80068AB0`/`0x80068AD8`.
///
/// # Arguments
/// - `player`: gameplay player object; the byte mask lives at
///   `player + stride + 0x7E0` and the `u16` scratch at
///   `player + 2*stride + 0x10`.
/// - `block`: eight `i32`s - `[pin_x, pin_y, x_min, x_max, y_min, y_max,
///   dir_x, dir_y]`.
/// - `mode`: `0` for the two-axis test, non-zero for the single-axis test.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the slot list and the `0x8030A040` table, and calls
/// `0x80068DE0` once per surviving actor.
///
/// # Safety
/// The slot record, list, mask and scratch arrays must be live for the loop;
/// `block` must allow eight word reads.
///
/// # Confidence
/// medium - all offsets, shifts and the three call shapes are literal; the
/// block field roles are inherited from [`d_actor_create_mng_map_actor_scrool_create_check`], and `0x80068DE0` is
/// not translated here.
pub unsafe fn hash_c924485_f_049_a9795(player: usize, block: *const i32, mode: i32) {
    let players = platform::read_u32(PLAYER_ARRAY_8042A1C8) as usize;
    let slot_index = DScStage::at(players).unk_120e();
    let slot_tag = DScStage::at(players).unk_120f();

    let table = platform::read_u32(W18_STAGE_TABLE_80429E98) as usize;
    let mut record = table.wrapping_add(slot_index as usize * 0x3B0);
    if (PlUnkRecord3b0::at(record as usize).unk_2c()) as i32 == 0 {
        record = 0;
    }
    let base = record.wrapping_add(slot_tag as usize * 4);

    let count = (PlUnkRecord3b0::at(base).unk_1b0()) as i32;
    if count == 0 {
        return;
    }
    let list = PlUnkRecord3b0::at(base).unk_b0() as usize;
    if list == 0 {
        return;
    }

    let pin_x = (ActUnk80059030Block::at(block as usize).unk_0()) as i32;
    let pin_y = (ActUnk80059030Block::at(block as usize).unk_4()) as i32;
    let x_min = (ActUnk80059030Block::at(block as usize).unk_8()) as i32;
    let x_max = (ActUnk80059030Block::at(block as usize).unk_c()) as i32;
    let y_min = ActUnk80059030Block::at(block as usize).unk_10();
    let y_max = ActUnk80059030Block::at(block as usize).unk_14();
    let dir_x = ActUnk80059030Block::at(block as usize).unk_18();
    let dir_y = ActUnk80059030Block::at(block as usize).unk_1c();

    let stride = (PlUnkRecord3b0::at(base).unk_2b0()) as i32;
    let mut mask_ptr = player.wrapping_add(stride as isize as usize).wrapping_add(0x7E0);
    let mut value_ptr = player
        .wrapping_add((stride as isize as usize).wrapping_mul(2))
        .wrapping_add(0x10);

    let mut actor_ptr = list;
    let mut index: i32 = 0;
    while index != count {
        if ActUnk80059030MaskPtr::at(mask_ptr as usize).unk_0() & 1 == 0 {
            let entry_index = ActUnk80059030ActorPtr::at(actor_ptr as usize).unk_0() as usize;
            let grid = TABLE_8030A040_E + entry_index * 0x28;
            let grid_flags = platform::read_u16(grid + 0x24);

            let e0c = platform::read_i32(grid + 0x0C);
            let e10 = platform::read_i32(grid + 0x10);
            let e14 = platform::read_i32(grid + 0x14);
            let e18 = platform::read_i32(grid + 0x18);
            let v1 = platform::read_u16(grid + 0x1C) as i32;
            let v2 = platform::read_u16(grid + 0x1E) as i32;
            let v3 = platform::read_u16(grid + 0x20) as i32;
            let v4 = platform::read_u16(grid + 0x22) as i32;
            let centre_x = ActUnk80059030ActorPtr::at(actor_ptr as usize).unk_2() as i32;
            let centre_y = ActUnk80059030ActorPtr::at(actor_ptr as usize).unk_4() as i32;

            // observed: 0x8006895C..0x800689A8.
            let actor_x_min = ((centre_x + e0c) - e14 - v3) >> 4;
            let actor_x_max = (v4 + centre_x + e0c + e14) >> 4;
            let actor_y_min = (((centre_y - e10) - e18) - v1) >> 4;
            let actor_y_max = (v2 + (centre_y - e10) + e18) >> 4;

            let side_x = if dir_x != 0 { actor_x_min } else { actor_x_max };
            let side_y = if dir_y != 0 { actor_y_min } else { actor_y_max };

            let mut hit = false;
            let mut skipped = false;
            if grid_flags & 0x10 != 0
                && platform::call2(
                    FN_80068310_E,
                    player as u32,
                    ActUnk80059030ActorPtr::at(actor_ptr as usize).unk_8(),
                ) == 0
            {
                skipped = true;
            }

            if !skipped {
                if mode == 0 {
                    if platform::call7(
                        FN_80068070_E,
                        player as u32,
                        pin_x as u32,
                        side_x as u32,
                        y_min as u32,
                        y_max as u32,
                        actor_y_min as u32,
                        actor_y_max as u32,
                    ) != 0
                    {
                        hit = true;
                    }
                    if platform::call7(
                        FN_80068070_E,
                        player as u32,
                        pin_y as u32,
                        side_y as u32,
                        x_min as u32,
                        x_max as u32,
                        actor_x_min as u32,
                        actor_x_max as u32,
                    ) != 0
                    {
                        hit = true;
                    }
                } else if side_x == pin_x {
                    if dir_x != 1 {
                        if dir_x < 0 {
                            hit = platform::call7(
                                FN_80068070_E,
                                player as u32,
                                x_max as u32,
                                actor_x_min as u32,
                                y_min as u32,
                                y_max as u32,
                                actor_y_min as u32,
                                actor_y_max as u32,
                            ) != 0;
                        } else {
                            hit = platform::call7(
                                FN_80068070_E,
                                player as u32,
                                x_min as u32,
                                actor_x_max as u32,
                                y_min as u32,
                                y_max as u32,
                                actor_y_min as u32,
                                actor_y_max as u32,
                            ) != 0;
                        }
                    }
                } else if side_y == pin_y && dir_y != 1 {
                    if dir_y < 0 {
                        hit = platform::call7(
                            FN_80068070_E,
                            player as u32,
                            y_max as u32,
                            actor_y_max as u32,
                            x_min as u32,
                            x_max as u32,
                            actor_x_min as u32,
                            actor_x_max as u32,
                        ) != 0;
                    } else {
                        hit = platform::call7(
                            FN_80068070_E,
                            player as u32,
                            y_min as u32,
                            actor_y_min as u32,
                            x_min as u32,
                            x_max as u32,
                            actor_x_min as u32,
                            actor_x_max as u32,
                        ) != 0;
                    }
                }
            }

            if hit {
                platform::call6(
                    FN_80068DE0_E,
                    player as u32,
                    actor_ptr as u32,
                    grid as u32,
                    mask_ptr as u32,
                    value_ptr as u32,
                    slot_tag as u32,
                );
            }
        }
        actor_ptr += 0x10;
        mask_ptr += 1;
        value_ptr += 2;
        index += 1;
    }
}

// ===========================================================================
// Wave 212, lane F - the phase-4 ramp, the record spawner, and the six-body
// actor/resource helper cluster at `0x80068D70..0x80069270`
// ===========================================================================
//
// Ten bodies that sit between the motion-ramp quadruple (`0x80068BC0`,
// `0x80068C50`, `0x80068CE0`, `0x80068D70`) and the ten-entry list at
// `0x80069240`/`0x80069270`. Two of the ten are the starts of new families and
// the rest are four-instruction-to-88-byte helpers.
//
// | address | size | Rust function | shape |
// |---|---|---|---|
// | `0x80068D70` | 100 | [`d_actor_create_mng_add_map_obj_zpos_count_layer2`] | ramp leg `+0x0C`, advances the counter |
// | `0x80068DE0` | 576 | [`hash_3_ddd5_ec1_77_aa6_db8`] | record-driven actor spawn with a pending-descriptor latch |
// | `0x80069020` | 60 | [`d_heap_allocator_construct`] | constructor: base ctor then vtable `+0x10` |
// | `0x80069060` | 88 | [`d_heap_allocator_destroy`] | `(object, count)` releaser with a base reset |
// | `0x800690C0` | 24 | [`d_heap_allocator_create_frm_heap`] | five-argument forwarder to `0x8016A7F0` |
// | `0x800690E0` | 4 | [`d_heap_allocator_adjust_frm_heap`] | one-instruction tail branch to `0x8016A8E0` |
// | `0x800690F0` | 20 | [`d_attention_construct`] | second constructor: vtable `+0x00` and a singleton latch |
// | `0x80069110` | 64 | [`d_attention_destruct`] | `(object, count)` releaser, mirror of `0x80069060` |
// | `0x80069240` | 40 | [`d_attention_entry`] | append to a ten-entry word list |
// | `0x80069270` | 360 | [`d_attention_search`] | nearest actor among ten ids on the x/y plane |
//
// The `r13`-relative stores in `0x80068DE0` and `0x800690F0` resolve with the
// module's `r13 = 0x8042F680` (the same base [`BURST_KIND_80429D28_F`] already
// uses):
//
// | global | bias | role |
// |---|---|---|
// | `0x80429D14` | `r13 - 0x596C` | pointer to the requester's flag byte |
// | `0x80429D18` | `r13 - 0x5968` | `u16` presence-bit pair of the record |
// | `0x80429D20` | `r13 - 0x5960` | `u64` mask, high word of `1 << n` |
// | `0x80429D24` | `r13 - 0x595C` | `u64` mask, low word of `1 << n` |
// | `0x80429D28` | `r13 - 0x5958` | tag byte of the last spawn |
// | `0x80429D50` | `r13 - 0x5930` | singleton pointer written by `0x800690F0` |

/// `0x80068D50` - advance a 30-step counter: `c = c + 1; if c >= 30 { c = 0 }`.
///
/// Not translated by this lane; dispatched by address because the ramp legs only
/// depend on its effect, not on its body.
pub(crate) const FN_80068D50_F: usize = 0x8006_8D50;

/// `0x8042BBD8` (`r2 - 0x74A8`) - image `8.0f`, the angular step of the last two
/// ramp legs.
pub(crate) const F_8042BBD8_F: usize = 0x8042_BBD8;

/// `0x8042BBDC` (`r2 - 0x74A4`) - image `-3100.0f`, the `+0x0C` ramp base.
pub(crate) const F_8042BBDC_F: usize = 0x8042_BBDC;

/// `0x8042BBE4` (`r2 - 0x749C`) - image `2.0f`, the scale of the two spawn
/// offsets `0x80068DE0` derives from the frame block.
pub(crate) const F_8042BBE4_F: usize = 0x8042_BBE4;

/// `0x8042BBE8` (`r2 - 0x7498`) - image `-1.0f`, the "no distance yet"
/// sentinel of `0x80069270`.
pub(crate) const F_8042BBE8_F: usize = 0x8042_BBE8;

/// `0x8042BBEC` (`r2 - 0x7494`) - image `0.0f`, the pivot of both comparisons in
/// `0x80069270`.
pub(crate) const F_8042BBEC_F: usize = 0x8042_BBEC;

/// `0x80068BC0` - ramp leg `+0x00`: `1900.0f - 16.0f * c`, advancing `+0x00`.
pub(crate) const FN_80068BC0_F: usize = 0x8006_8BC0;

/// `0x80068C50` - ramp leg `+0x04`: `-2500.0f + 16.0f * c`, advancing `+0x04`.
pub(crate) const FN_80068C50_F: usize = 0x8006_8C50;

/// `0x80068CE0` - ramp leg `+0x08`: `400.0f - 8.0f * c`, advancing `+0x08`.
pub(crate) const FN_80068CE0_F: usize = 0x8006_8CE0;

/// `0x8006CA80` is reached through [`SPAWN_80064610`]; the two SDA words below
/// describe the descriptor `0x80068DE0` latches for the spawned actor.
pub(crate) const BURST_FLAGS_PTR_80429D14_F: usize = 0x8042_9D14;

/// `0x80429D18` - `u16` the spawner also copies into `+0x354` of the new actor.
pub(crate) const BURST_BITS_80429D18_F: usize = 0x8042_9D18;

/// `0x80429D20` - high word of the pending `u64` presence mask.
pub(crate) const BURST_MASK_HI_80429D20_F: usize = 0x8042_9D20;

/// `0x80429D24` - low word of the pending `u64` presence mask.
pub(crate) const BURST_MASK_LO_80429D24_F: usize = 0x8042_9D24;

/// `0x8030A040` - base of the descriptor table whose stride is `0x28`; the first
/// `u16` of each entry is the actor type id (`0x2EB` means "never spawn").
pub(crate) const ACTOR_TABLE_8030A040_F: usize = 0x8030_A040;

/// `0x802DD1EC` - the Metrowerks 64-bit left shift, called as `(0, 1, n)` to
/// build `1 << n`. Documented in `crate::runtime::cpp`.
pub(crate) const FN_802DD1EC_F: usize = 0x802D_D1EC;

/// `0x8016A740` - base constructor run by [`d_heap_allocator_construct`]; it installs the
/// `0x803296A8` vtable at `+0x10`, which the caller then overwrites.
pub(crate) const FN_8016A740_F: usize = 0x8016_A740;

/// `0x8016A780` - `(object, flag)` base release run by [`d_heap_allocator_destroy`].
pub(crate) const FN_8016A780_F: usize = 0x8016_A780;

/// `0x8016A7F0` - six-argument initialiser reached by the tail branch in
/// [`d_heap_allocator_create_frm_heap`].
pub(crate) const FN_8016A7F0_F: usize = 0x8016_A7F0;

/// `0x8030EFF8` - vtable installed at `+0x10` by [`d_heap_allocator_construct`].
pub(crate) const VTABLE_8030EFF8_F: u32 = 0x8030_EFF8;

/// `0x8030F010` - vtable installed at `+0x00` by [`d_attention_construct`].
pub(crate) const VTABLE_8030F010_F: u32 = 0x8030_F010;

/// `0x80429D50` - SDA word that [`d_attention_construct`] points at the new object.
pub(crate) const SINGLETON_80429D50_F: usize = 0x8042_9D50;

/// `0x80162D00` - id-to-actor resolver used by the ten-entry scan in
/// [`d_attention_search`].
pub(crate) const FN_80162D00_F: usize = 0x8016_2D00;

/// `0x802EF398` - `f32` table indexed by `actor + 0x380`, the x offset that
/// [`d_attention_search`] subtracts from the actor's x before measuring distance.
pub(crate) const OFFSET_TABLE_802EF398_F: usize = 0x802E_F398;

/// Calls a one-argument function that returns its result in `f1`.
///
/// # Safety
/// `addr` must name a function taking one word and returning a single.
pub(crate) unsafe fn call_f32_1_F(addr: usize, arg: u32) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(u32) -> f32);
    function(arg)
}

/// Calls a three-word function that returns a 64-bit value in `r3:r4`.
///
/// # Safety
/// `addr` must name a function with that signature.
pub(crate) unsafe fn call_u64_3_F(addr: usize, a: u32, b: u32, c: u32) -> u64 {
    let function = crate::platform::guest_fn!(addr, fn(u32, u32, u32) -> u64);
    function(a, b, c)
}

/// Calls actor slot `+0x70` with the buffer first and the actor second.
///
/// The slot fills an eight-byte, two-single result block; `0x80069270` calls it
/// twice and takes the x of the first answer and the y of the second, exactly as
/// the instruction stream does.
///
/// # Safety
/// `actor + 0x60` must hold a live vtable and `out` must be eight writable bytes.
pub(crate) unsafe fn call_actor_pos_F(actor: usize, out: *mut f32) {
    let vtable = platform::read_u32(actor + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
    let method = ActUnkCallActorPosFVtableView::at(vtable).unk_70() as usize;
    platform::call2(method, out as u32, actor as u32);
}

// ---------------------------------------------------------------------------
// 0x80068DE0 - spawn an actor from a placement record
// ---------------------------------------------------------------------------

/// Spawns the actor named by a placement record and latches a pending
/// descriptor for it.
///
/// The record is fourteen bytes (`u16` fields at `+0`, `+2`, `+4`, `+6`, a word
/// at `+8`, a byte at `+0x0D`) and the frame block supplies the live origin and
/// presence bits. Sequence (observed):
///
/// 1. `table[record[0]].u16 == 0x2EB` (stride `0x28` at `0x8030A040`) means "no
///    actor for this record": return `0` without touching anything.
/// 2. pick the z leg of the four-step ramp: frame bit `0x24 & 8` selects the
///    `+0x08`/`+0x0C` pair, `record[0x0D] != 0` selects the second leg of that
///    pair. All four are called with `counters` in `r3` (still live at each
///    `bl`; `r4` still holds the record, which the legs ignore).
/// 3. build the three-float position block the spawner reads:
///    `x = record[1] + frame[+4]`, `y = -(record[2] - frame[+8])`,
///    `z = <ramp leg>`; the two integer conversions are signed (`xoris` against
///    the `0x43300000_80000000` bias pair).
/// 4. latch the pending descriptor: the flag-byte pointer at `0x80429D14`, the
///    record's `u16` at `+6` into `0x80429D18`, `record[0x0D]` into the
///    `0x80429D28` tag, and `0` into both mask words.
/// 5. for each non-zero byte of that `u16` (high byte first, then low, so the
///    low one wins when both are set) store `1 << (byte - 1)` as the `u64` at
///    `0x80429D20`.
/// 6. `0x80064610(table[record[0]], record[+8], &block, 0, record[0x0D])`.
/// 7. when an actor came back and `record[0] >= 10`, copy the descriptor into
///    `+0x349..+0x366` and, if `+0x318` and `+0x31C` are still `0.0`, seed them
///    with `2.0f * frame[+0x14]` and `2.0f * frame[+0x18]`. Whatever the record
///    index, a successful spawn also sets bit `0` of the flag byte.
///
/// # Original
/// - Ghidra: `FUN_80068de0` at `0x80068DE0` (576 bytes)
/// - Symbol: `hash_3DDD5EC1_77AA6DB8`
/// - Evidence: `work/ghidra/main-gb/export/80068de0_FUN_80068de0.c`
/// - observed: `bclr 20,0` at `0x8006901C`, so the 576-byte `functions.tsv` size
///   is the real extent; the `bl 0x802DCD70` at `0x80068DF0` and the
///   `bl 0x802DCDBC` at `0x8006900C` are the `__savegprlr_26` /
///   `__restgprlr_26` prologue and epilogue helpers and carry no arguments.
/// - observed: `lhzx r0,r9,r0` with `r9 = 0x8030A040` and `r0 = kind * 0x28`
///   gives the `0x2EB` test its stride; the same lookup is repeated at
///   `0x80068F50` for the spawn's first argument.
/// - observed: the early exit sets `r3 = 0` explicitly, so the body returns the
///   spawned actor (or `0`), even though the export types it `void`.
/// - observed: `0x8042BBE0` = `0.0f` is the compare pivot at `0x80068FA8`, and
///   `0x8042BBE4` = `2.0f` is the scale at `0x80068FE4`.
/// - observed: every one of the five integer-to-float conversions uses the
///   `0x43300000` + `xoris 0x8000` pair against the double at `0x8042BBC8`
///   (`0x43300000_80000000`, i.e. `2^52 + 2^31`), so all five read the word as
///   **signed**.
///
/// # Arguments
/// - `counters`: `r3`, the ramp-counter block whose
///   `+0x00`/`+0x04`/`+0x08`/`+0x0C` words the four legs read and advance.
/// - `record`: the fourteen-byte placement record.
/// - `frame`: request block; `+0x04`, `+0x08`, `+0x14`, `+0x18` are read and
///   `+0x24` supplies both the ramp select bit and the spawned `+0x364`.
/// - `flags`: pointer to the requester's flag byte; bit `0` is set on success.
/// - `value`: word forwarded into the spawned actor's `+0x350`.
/// - `tag`: byte forwarded into the spawned actor's `+0x349`.
///
/// # Returns
/// The new actor, or `0`.
///
/// # Side effects
/// Six SDA stores, one `0x80064610` spawn with up to two `0x802DD1EC` mask
/// builds in front of it, and up to eleven stores on the new actor.
///
/// # Safety
/// `record` must be readable for fourteen bytes, `frame` for `0x26` bytes,
/// `flags` must be a writable byte, and the spawner must be live.
///
/// # Confidence
/// medium - every branch, constant, offset, store order and mask build is
/// literal; the descriptor's field *names* are inferred because the four SDA
/// words have no other reader in this lane, and `0x80064610`'s return value is
/// taken from this module's own note that all of its callers test `r3`.
pub unsafe fn hash_3_ddd5_ec1_77_aa6_db8(
    counters: u32,
    record: usize,
    frame: usize,
    flags: usize,
    value: u32,
    tag: u8,
) -> u32 {
    let kind = ActUnk80059030Record::at(record).unk_0() as usize;
    let entry = platform::read_u16(ACTOR_TABLE_8030A040_F + kind * 0x28);
    if entry == 0x2EB {
        return 0;
    }

    let record_tag = ActUnk80059030Record::at(record).unk_d();
    let phase = if (ActUnk80068de0FrameView::at(frame).unk_24() & 8) != 0 {
        if record_tag != 0 {
            // Translated above; the other three legs are dispatched by address.
            call_f32_1_F(0x80068D70, counters)
        } else {
            call_f32_1_F(FN_80068CE0_F, counters)
        }
    } else if record_tag != 0 {
        call_f32_1_F(FN_80068C50_F, counters)
    } else {
        call_f32_1_F(FN_80068BC0_F, counters)
    };

    // observed: `r1 + 8`, whose address 0x80064610 keeps in `0x80429D98`.
    let mut block = crate::platform::GuestLocal::at_frame(8, [0f32; 3]);
    block[0] = (ActUnk80059030Record::at(record).unk_2() as u32)
        .wrapping_add(ActUnk80068de0FrameView::at(frame).unk_4()) as i32 as f32;
    block[1] = (ActUnk80059030Record::at(record).unk_4() as u32)
        .wrapping_sub(ActUnk80068de0FrameView::at(frame).unk_8())
        .wrapping_neg() as i32 as f32;
    block[2] = phase;

    let bits = ActUnk80059030Record::at(record).unk_6();
    platform::write_u32(BURST_FLAGS_PTR_80429D14_F, flags as u32);
    platform::write_u16(BURST_BITS_80429D18_F, bits);
    platform::write_u8(BURST_KIND_80429D28_F, record_tag);
    platform::write_u32(BURST_MASK_HI_80429D20_F, 0);
    platform::write_u32(BURST_MASK_LO_80429D24_F, 0);

    // observed 0x80068EDC/0x80068EE8: the low byte (`lbz r3,1(&bits)`) is queried
    // first, then the high byte (`lbz r26,0(&bits)`); both arms write the same
    // globals, so the high byte's mask wins.
    let mut mask_hi = 0u32;
    let mut mask_lo = 0u32;
    let low = (bits & 0x00FF) as u32;
    if low != 0 {
        let mask = call_u64_3_F(FN_802DD1EC_F, 0, 1, low - 1);
        mask_hi = (mask >> 32) as u32;
        mask_lo = mask as u32;
        platform::write_u32(BURST_MASK_HI_80429D20_F, mask_hi);
        platform::write_u32(BURST_MASK_LO_80429D24_F, mask_lo);
    }
    let high = (bits >> 8) as u32;
    if high != 0 {
        let mask = call_u64_3_F(FN_802DD1EC_F, 0, 1, high - 1);
        mask_hi = (mask >> 32) as u32;
        mask_lo = mask as u32;
        platform::write_u32(BURST_MASK_HI_80429D20_F, mask_hi);
        platform::write_u32(BURST_MASK_LO_80429D24_F, mask_lo);
    }

    let spawned = platform::call5(
        SPAWN_80064610,
        entry as u32,
        ActUnk80059030Record::at(record).unk_8(),
        block.as_mut_ptr() as u32,
        0,
        record_tag as u32,
    );
    if spawned == 0 {
        return 0;
    }

    let actor = spawned as usize;
    if kind >= 10 {
        DActor::at(actor as usize).set_unk_349(tag);
        DActor::at(actor as usize).set_spawn_flags_ptr(flags as u32);
        DActor::at(actor as usize).set_respawn_timer_ptr(value);
        platform::write_u16(actor + DActor::OFFSET_UNK_354, bits);
        platform::write_u32(actor + DActor::OFFSET_UNK_358, mask_hi);
        platform::write_u32(actor + DActor::OFFSET_UNK_358 + 0x4, mask_lo);
        DActor::at(actor as usize).set_block_hit_pending(false);
        DActor::at(actor as usize).set_unk_364(ActUnk80068de0FrameView::at(frame).unk_24());
        if DActor::at(actor as usize).visible_size().x() == 0.0
            && DActor::at(actor as usize).visible_size().y() == 0.0
        {
            let scale = platform::read_f32(F_8042BBE4_F);
            DActor::at(actor as usize).visible_size().set_x(scale * (ActUnk80068de0FrameView::at(frame).unk_14() as i32 as f32));
            DActor::at(actor as usize).visible_size().set_y(scale * (ActUnk80068de0FrameView::at(frame).unk_18() as i32 as f32));
        }
    }
    ActUnk80059030Flags::at(flags).set_unk_0(ActUnk80059030Flags::at(flags).unk_0() | 1);
    spawned
}

// ===========================================================================
// Wave 213 lane A - the 0x800693E0..0x80069720 target/ownership cluster
// ===========================================================================
//
// Ten bodies from one main.dol run, all between the nearest-target query
// `0x80069270` (translated earlier) and the sound-record constructor
// `0x80069820` (lane B).
//
// * `0x800693E0` is the second half of the "find an interaction target" pair:
//   it scans the four player slots for the nearest actor that is not the caller
//   and does not carry event flag `0x53`, and keeps it while its squared x/y
//   distance from an origin stays under `65536.0f`.
// * `0x80069510` / `0x80069520` / `0x80069530` are the ownership latch byte at
//   `0x80429D68` and its reader, and the mask lookup that is switched off while
//   the latch is set.
// * `0x80069580`, `0x80069590`, `0x800695F0` and `0x80069600` are the four
//   eight-byte tail branches into the sound manager `0x8019CExx`/`0x8019D0xx`.
// * `0x80069610` maps a kind id (and, for two kinds, a small selector) to a
//   mask word, through a literal decision tree that ends in a self-branch for
//   the unhandled inputs.
// * `0x80069720` builds the `0xD01000`-flagged record, publishes it through the
//   UI dispatcher `0x8042A488` and installs the five hook pointers that
//   `0x800695A0..0x800695E0` supply.
//
// Every size below was re-derived from the prologue and the closing `blr` (or
// the closing tail branch); all ten match `work/ghidra/main-gb/export/
// functions.tsv` and none is a 16/20-byte prologue artefact. New constants
// carry the `W213A_`/`_A` suffix; `W74_SOUND_8042A4A8`, `W18_UI_8042A488`,
// `da_pl_base_is_demo`, `da_pl_base_is_status`, `da_py_mng_get_player`, `call_actor_pos_F`,
// `read_f32`/`write_f32` and the `r13 = 0x8042F680` / `r2 = 0x80433080` bases
// are reused rather than redeclared.

// ---------------------------------------------------------------------------
// Addresses and helpers used below
// ---------------------------------------------------------------------------

/// The `float` at `0x8042BBF0` (`r2 - 0x7490`). `// observed:` `0x47800000`,
/// i.e. `65536.0f`; the squared-distance ceiling of [`d_attention_search_player`], which is
/// `256.0f` of real distance.
pub(crate) const W213A_CEILING_8042BBF0_A: usize = 0x8042_BBF0;

/// `0x80429D68` (`r13 - 0x5918`): the ownership latch byte written by
/// `0x80069500` (`1`), cleared by [`d_audio_off_forbid_remote_se`] and read by
/// [`d_audio_is_forbid_remote_se`]. The neighbouring `0x80429D69..0x80429D6B` bytes are the
/// configuration bytes of lane B's `0x80069Axx` cluster.
pub(crate) const W213A_LATCH_80429D68_A: usize = 0x8042_9D68;

/// `0x802EF3A8` (`lis 0x802F` + `addi -0x0C58`): word table indexed by slot,
/// read by [`d_audio_get_remote_player`] only while the latch byte is clear.
pub(crate) const W213A_TABLE_802EF3A8_A: usize = 0x802E_F3A8;

/// `0x802EF3B8`: word table indexed by the low nibble of the selector
/// (kind `3` of [`d_audio_cvt_snd_scene`]).
pub(crate) const W213A_TABLE_802EF3B8_A: usize = 0x802E_F3B8;

/// `0x802EF3E0`: word table indexed by the low two bits of the selector
/// (kind `8` of [`d_audio_cvt_snd_scene`]).
pub(crate) const W213A_TABLE_802EF3E0_A: usize = 0x802E_F3E0;

/// `0x80315B98`: the shared mode word (`lis 0x8031` + `addi 0x5B90`, word at
/// `+8`). Kinds `5`/`7` of [`d_audio_cvt_snd_scene`] and its kind-`6` arm both read it.
pub(crate) const W213A_MODE_80315B98_A: usize = 0x8031_5B98;

/// `0x80429F80` (`r13 - 0x5700`; the 16-bit offset 0xA900 is signed): SDA word whose bit `4` picks `0x14` over
/// `0x12` for kind `9` of [`d_audio_cvt_snd_scene`].
pub(crate) const W213A_FLAGS_80424D80_A: usize = 0x8042_9F80;

/// `0x8019CE70` - sound-manager entry behind [`d_audio_enter_sys_err`].
pub(crate) const W213A_SOUND_8019CE70_A: usize = 0x8019_CE70;
/// `0x8019CEF0` - sound-manager entry behind [`d_audio_exit_sys_err`].
pub(crate) const W213A_SOUND_8019CEF0_A: usize = 0x8019_CEF0;
/// `0x8019CFB0` - sound-manager entry behind [`d_audio_enter_sys_warn`].
pub(crate) const W213A_SOUND_8019CFB0_A: usize = 0x8019_CFB0;
/// `0x8019D040` - sound-manager entry behind [`d_audio_exit_sys_warn`].
pub(crate) const W213A_SOUND_8019D040_A: usize = 0x8019_D040;

/// `0x8016E630` - five-argument block constructor used by [`d_audio_init`];
/// also the callee of `0x800690C0`'s tail branch in this module.
pub(crate) const W213A_FN_8016E630_A: usize = 0x8016_E630;

/// `0x802B9170` - `() -> u32` / `(token)`: the bracket pair around the
/// construction, called with no argument first and with its own result after
/// the record is published.
pub(crate) const W213A_FN_802B9170_A: usize = 0x802B_9170;

/// `0x80194950` - no-argument entry called just before the dispatcher post.
pub(crate) const W213A_FN_80194950_A: usize = 0x8019_4950;

/// `0x802D4830` - `(block)`: clears the 32-byte stack block that
/// [`d_audio_init`] posts.
pub(crate) const W213A_FN_802D4830_A: usize = 0x802D_4830;

/// `0x80109340` - `() -> object` called three times to fetch the object whose
/// `+0x1E4`, `+0x1E8` and `+0x1EC` words receive the first three hooks.
pub(crate) const W213A_FN_80109340_A: usize = 0x8010_9340;

/// `0x80107F10` - `() -> object` called twice to fetch the object whose
/// `+0x34` and `+0x38` words receive the last two hooks.
pub(crate) const W213A_FN_80107F10_A: usize = 0x8010_7F10;

/// `0x8030F044` - descriptor passed as the third argument of `0x8016E630`.
pub(crate) const W213A_DAT_8030F044_A: usize = 0x8030_F044;

/// `0x800695A0` / `0x800695B0` / `0x800695C0` - the three eight-byte tail
/// branches into the sound manager (`0x8019CD30`, `0x8019CD70`, `0x8019CE00`)
/// installed at `+0x1E4`, `+0x1E8`, `+0x1EC`. They are code, but Ghidra only
/// kept them as `DAT_*`/`LAB_*` immediates, so they are named by address here.
pub(crate) const W213A_HOOK_800695A0_A: u32 = 0x8006_95A0;
pub(crate) const W213A_HOOK_800695B0_A: u32 = 0x8006_95B0;
pub(crate) const W213A_HOOK_800695C0_A: u32 = 0x8006_95C0;
/// `0x800695D0` / `0x800695E0` - the two hooks installed at `+0x34` / `+0x38`;
/// they tail-branch to `0x80194D40` (with the argument moved from `r3` to `r4`)
/// and to `0x80194DF0`.
pub(crate) const W213A_HOOK_800695D0_A: u32 = 0x8006_95D0;
pub(crate) const W213A_HOOK_800695E0_A: u32 = 0x8006_95E0;

/// `0x820000`-flagged record ids of [`d_audio_init`]: the constructor's flag
/// word and the word it stores at block offset `+0x1C`.
pub(crate) const W213A_RECORD_FLAGS_0D01000_A: u32 = 0x00D0_1000;
pub(crate) const W213A_RECORD_TAG_0D00000_A: u32 = 0x00D0_0000;

/// Calls a no-argument function and keeps the word it leaves in `r3`.
///
/// # Safety
/// `addr` must name a function with that signature.
pub(crate) unsafe fn call0_r_A(addr: usize) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn() -> u32);
    function()
}

// ===========================================================================
// Wave 213 lane B - the 0x80069820..0x8006A1F0 sound-effect record cluster
// ===========================================================================
//
// Ten bodies from one main.dol run. Three SDA slots (`0x80429D5C`,
// `0x80429D60`, `0x80429D64`) hold heap records of `0x17C`, `0x17C` and
// `0x74` bytes; `0x80069820` constructs them, `0x80069C50` destroys all
// three, and the two `0x80069xxx` delete helpers are the per-record
// destructors. The `0x8006A1xx` group is a small configuration block
// (one `u16` and three bytes in SDA) refreshed from the UI dispatcher
// `0x8042A488` and from the packed word at `0x803741D0 + 0xA0`.
//
// Every size below was re-derived from the prologue and the closing `blr`;
// all ten match `work/ghidra/main-gb/export/functions.tsv`, and none is a
// 16/20-byte prologue artefact. New constants are suffixed `_B`; existing
// module constants (`ALLOC_802B9210_F`, `W92_*`, `W18_UI_8042A488`,
// `SOUND_HANDLE_80429D5C_E`, `W97_EFFECT_OWNER_80429D60`,
// `DEALLOC_802B9280`) are reused rather than redeclared.

// ---------------------------------------------------------------------------
// Addresses and field offsets used below
// ---------------------------------------------------------------------------

/// `0x8030F154` - base-class vtable installed first on the two large records.
pub(crate) const W213B_VTABLE_8030F154: u32 = 0x8030_F154;
/// `0x8030F120` - final vtable of the first record (slot `0x80429D5C`).
pub(crate) const W213B_VTABLE_8030F120: u32 = 0x8030_F120;
/// `0x8030F0B8` - final vtable of the second record (slot `0x80429D60`).
pub(crate) const W213B_VTABLE_8030F0B8: u32 = 0x8030_F0B8;
/// `0x8030F0F0` - base-class vtable installed first on the small record.
pub(crate) const W213B_VTABLE_8030F0F0: u32 = 0x8030_F0F0;
/// `0x8030F058` - final vtable of the small record (slot `0x80429D64`).
pub(crate) const W213B_VTABLE_8030F058: u32 = 0x8030_F058;

/// `0x800699D0` - Ghidra `LAB_800699D0`, the 36-byte initialiser registered
/// on both large records (its bytes are real code ending in `blr` at
/// `0x800699F0`, but Ghidra saw it only as an immediate operand).
pub(crate) const W213B_INIT_800699D0: usize = 0x8006_99D0;
/// `0x80069A00` - the delete helper shared by the two large records.
pub(crate) const W213B_FN_80069A00: usize = 0x8006_9A00;
/// `0x80069B60` - Ghidra `LAB_80069B60`, the 12-byte initialiser
/// (`p[0] = 0`) registered on the small record.
pub(crate) const W213B_INIT_80069B60: usize = 0x8006_9B60;
/// `0x80069B70` - the delete helper of the small record.
pub(crate) const W213B_FN_80069B70: usize = 0x8006_9B70;

/// `0x80429D64` (`r13 - 0x591C`): SDA pointer to the third (`0x74`-byte)
/// record. The siblings at `0x80429D5C` / `0x80429D60` are
/// [`SOUND_HANDLE_80429D5C_E`] / [`W97_EFFECT_OWNER_80429D60`].
pub(crate) const W213B_SLOT_80429D64: usize = 0x8042_9D64;

/// `0x8042792E` (`r13 - 0x7D52`): the configuration halfword.
pub(crate) const W213B_CFG_U16_8042792E: usize = 0x8042_792E;
/// `0x80429D69` (`r13 - 0x5917`): configuration byte 0.
pub(crate) const W213B_CFG_BYTE_80429D69: usize = 0x8042_9D69;
/// `0x80429D6A` (`r13 - 0x5916`): configuration byte 1.
pub(crate) const W213B_CFG_BYTE_80429D6A: usize = 0x8042_9D6A;
/// `0x80429D6B` (`r13 - 0x5915`): configuration byte 2.
pub(crate) const W213B_CFG_BYTE_80429D6B: usize = 0x8042_9D6B;

/// `0x80196690` - `(ui) -> u16`, the configured halfword.
pub(crate) const W213B_FN_80196690: usize = 0x8019_6690;
/// `0x80196820` - `(ui) -> u8`, configuration byte 0.
pub(crate) const W213B_FN_80196820: usize = 0x8019_6820;
/// `0x80196830` - `(ui) -> u8`, configuration byte 1.
pub(crate) const W213B_FN_80196830: usize = 0x8019_6830;
/// `0x801969B0` - `(ui) -> u8`, configuration byte 2.
pub(crate) const W213B_FN_801969B0: usize = 0x8019_69B0;
/// `0x801021B0` - `() -> u32`, the "override active" predicate.
pub(crate) const W213B_FN_801021B0: usize = 0x8010_21B0;
/// `0x803741D0` - table whose `+0xA0` word packs the three override bytes.
pub(crate) const W213B_TABLE_803741D0: usize = 0x8037_41D0;

// ---------------------------------------------------------------------------
// 0x80069A00 / 0x80069B70 / 0x80069F30 - flush, then optionally free
// ---------------------------------------------------------------------------

/// Flushes the record through `0x8027A200`, then frees it when `flag` is
/// positive; always returns `object`.
///
/// `0x80069A00`, `0x80069B70` and `0x80069F30` are byte-identical bodies, so
/// they share one description. The second `beq` at `0x80069A24` targets the
/// very next instruction and is a dead compiler artefact; the live tests are
/// `object != 0` and `flag > 0` (`cmpwi` + `bc 4,1`).
///
/// # Original
/// - Ghidra: `FUN_80069A00` at `0x80069A00` (88 bytes)
/// - Symbol: `NMSndObjectCmn<12>::SoundHandlePrm::~SoundHandlePrm`
/// - Evidence: `work/ghidra/main-gb/export/80069a00_FUN_80069a00.c`
/// - Prologue 32 bytes, `blr` at `0x80069A54`; real extent `0x58` = 88 bytes.
///
/// # Arguments
/// - `object`: the record to flush, or `0`.
/// - `flag`: signed; the free runs only when it is `> 0`.
///
/// # Returns
/// `object`, unchanged (`mr r3,r30` before the epilogue).
///
/// # Side effects
/// `0x8027A200()` (no printed argument) and, when `flag > 0`,
/// `0x802B9280(object)`.
///
/// # Safety
/// A non-null `object` must be a live record of this cluster.
///
/// # Confidence
/// high - three instructions of logic, all literal.
pub unsafe fn nm_snd_object_cmn_12_sound_handle_prm_sound_handle_prm(object: usize, flag: i32) -> usize {
    if object != 0 {
        platform::call0(W92_FLUSH_8027A200);
        if flag > 0 {
            platform::call1(DEALLOC_802B9280, object as u32);
        }
    }
    object
}

/// Byte-identical twin of [`nm_snd_object_cmn_12_sound_handle_prm_sound_handle_prm`]; registered as the destructor of the
/// small (`0x74`-byte) record at `0x80069820`.
///
/// # Original
/// - Ghidra: `FUN_80069B70` at `0x80069B70` (88 bytes)
/// - Symbol: `NMNonPosSndObject<2>::SoundHandlePrm::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/80069b70_FUN_80069b70.c`
/// - Prologue 32 bytes, `blr` at `0x80069BC4`; real extent `0x58` = 88 bytes.
///
/// # Arguments
/// - `object`: the record to flush, or `0`.
/// - `flag`: signed; the free runs only when it is `> 0`.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Same as [`nm_snd_object_cmn_12_sound_handle_prm_sound_handle_prm`].
///
/// # Safety
/// Same as [`nm_snd_object_cmn_12_sound_handle_prm_sound_handle_prm`].
///
/// # Confidence
/// high - the body is instruction-for-instruction the same as `0x80069A00`.
pub unsafe fn nm_non_pos_snd_object_2_sound_handle_prm_dtor(object: usize, flag: i32) -> usize {
    if object != 0 {
        platform::call0(W92_FLUSH_8027A200);
        if flag > 0 {
            platform::call1(DEALLOC_802B9280, object as u32);
        }
    }
    object
}

/// Third copy of the flush/free helper; the delete entry of the record whose
/// destructor was registered at `0x80069FD0`.
///
/// # Original
/// - Ghidra: `FUN_80069F30` at `0x80069F30` (88 bytes)
/// - Symbol: `NMNonPosSndObject<1>::SoundHandlePrm::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/80069f30_FUN_80069f30.c`
/// - Prologue 32 bytes, `blr` at `0x80069F84`; real extent `0x58` = 88 bytes.
///
/// # Arguments
/// - `object`: the record to flush, or `0`.
/// - `flag`: signed; the free runs only when it is `> 0`.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Same as [`nm_snd_object_cmn_12_sound_handle_prm_sound_handle_prm`].
///
/// # Safety
/// Same as [`nm_snd_object_cmn_12_sound_handle_prm_sound_handle_prm`].
///
/// # Confidence
/// high - the body is instruction-for-instruction the same as `0x80069A00`.
pub unsafe fn nm_non_pos_snd_object_1_sound_handle_prm_dtor(object: usize, flag: i32) -> usize {
    if object != 0 {
        platform::call0(W92_FLUSH_8027A200);
        if flag > 0 {
            platform::call1(DEALLOC_802B9280, object as u32);
        }
    }
    object
}

// ===========================================================================
// Wave 282 lane A - the `0x8030F154` base vtable of the `0x17C`-byte effect
// records (`0x8030F15C..0x8030F188`, eleven slots)
// ===========================================================================
//
// `0x8030F154` is installed as word 0 of every `0x17C`-byte effect record and
// is then overwritten by a derived-class vtable. The installed value is the
// table header (two stripped EABI words `0, 0` at `0x8030F154`/`0x8030F158`);
// the eleven method words run `0x8030F15C..0x8030F188` and are followed by the
// next table's header. Dispatch is `8 + 4*slot`.
//
// Four `lis`/`addi` pairs materialise it, all in `main.dol`:
//
// | installer | `lis` sites | stores | record |
// |---|---|---|---|
// | `0x80069820` | `0x80069854`, `0x800698D4` | `0x80069864`, `0x800698E4` | the two `0x17C`-byte SDA effect records at `0x80429D5C`/`0x80429D60` |
// | `0x80104140` (`wm_effect_pool_init`) | `0x80104490`, `0x80104510` | `0x801044A0`, `0x80104520` | the two `0x17C`-byte worldmap effect-pool children at `pool + 0x08`/`+0x0C` |
//
// The five shared slots (1..5) are already translated in `crate::audio::seq`
// and `crate::audio::ax`: `0x802755D0`, `0x80275610`, `0x80275590`,
// `0x802755B0` and `0x80197570`. The six bodies below are the uncovered slots
// 0 and 6..10. Slot 0 is the record's deleting destructor; slots 6..10 are the
// four cue-row publishers and the rank-based variant, all operating on the
// record's `0x14`-stride row table at `+0x64`:
//
// | offset | role |
// |---|---|
// | `+0x00` | vtable header (`0x8030F154` while the base class is installed) |
// | `+0x54` | row count |
// | `+0x5C` | cue object handed to `0x8019ECE0` |
// | `+0x64` | row cue handle (`+0x9C` of the handle is the cue id) |
// | `+0x68` | row tag compared with the caller's third word |
// | `+0x6C` | per-row level written by the fade block |
// | `+0x70` | row level default |
// | `+0x74` | per-row remaining-count word |
//
// Slot 8 (`0x8006BA90`) is retained by both derived vtables
// (`0x8030F128[8]`, `0x8030F0C0[8]`), so one body serves all three tables.
// `bcctrl` is treated as a call and conditional `bclr`/`bc` fall through; no
// target here has an interior branch into another target.

/// `0x8042AE28` (`r13 - 0x51D8`) - the shared game-sound object that owns the
/// cue predicates. Same slot as `crate::audio::ax::SDA_SOUND_OBJECT`.
pub(crate) const W282_SOUND_OBJECT_8042AE28: usize = 0x8042_AE28;
/// `0x8042AE08` (`r13 - 0x51F8`) - the game sound-system object. Same slot as
/// `crate::audio::ax::SDA_SOUND_SYSTEM`; `+0x100` is the cue table.
pub(crate) const W282_SOUND_SYSTEM_8042AE08: usize = 0x8042_AE08;
/// `0x8042BC14` (`r2 - 0x746C`) - fourth word of the four-word fade record;
/// the level applied by the `flags & 2` poke. `// unknown:` the value.
pub(crate) const W282_F32_8042BC14: usize = 0x8042_BC14;

/// `0x802DCA98` - run a destructor over a fixed-stride vector.
pub(crate) const W282_VECTOR_DESTROY_802DCA98: usize = 0x802D_CA98;
/// `0x80197380` - releases a cue object's shared state (`(object, free)`).
pub(crate) const W282_CUE_RELEASE_80197380: usize = 0x8019_7380;
/// `0x8019DC90` - "may this cue start now" predicate.
pub(crate) const W282_CUE_MAY_START_8019DC90: usize = 0x8019_DC90;
/// `0x80196660` - resolves one cue id through the sound manager.
pub(crate) const W282_CUE_ID_80196660: usize = 0x8019_6660;
/// `0x80275760` - reads a cue's packed status halfword.
pub(crate) const W282_CUE_STATUS_80275760: usize = 0x8027_5760;
/// `0x80275770` - reads a cue row's kind (1 = sequence row).
pub(crate) const W282_CUE_KIND_80275770: usize = 0x8027_5770;
/// `0x80275780` - fills a seven-word cue query record.
pub(crate) const W282_CUE_QUERY_80275780: usize = 0x8027_5780;
/// `0x8027B160` - attaches a row to the first lookup table.
pub(crate) const W282_ROW_ATTACH_8027B160: usize = 0x8027_B160;
/// `0x8027B1C0` - attaches a row to the alternate lookup table.
pub(crate) const W282_ROW_ATTACH_8027B1C0: usize = 0x8027_B1C0;
/// `0x80266250` - releases one collected JAS object.
pub(crate) const W282_RELEASE_80266250: usize = 0x8026_6250;
/// `0x80267420` - single-precision stream poke (`(f32, handle, 0)`).
pub(crate) const W282_STREAM_LEVEL_80267420: usize = 0x8026_7420;
/// `0x802674C0` - second single-precision stream level poke.
pub(crate) const W282_STREAM_LEVEL2_802674C0: usize = 0x8026_74C0;
/// `0x80267390` - applies one integer stream parameter word.
pub(crate) const W282_STREAM_WORD_80267390: usize = 0x8026_7390;
/// `0x8019ECE0` - publishes the four-word fade record onto one cue object.
pub(crate) const W282_CUE_FADE_8019ECE0: usize = 0x8019_ECE0;
/// `0x80196190` - publishes one cue row through the level/pan helper.
pub(crate) const W282_CUE_PUBLISH_80196190: usize = 0x8019_6190;
/// `0x80197400` - posts the started row to the sequence timer.
pub(crate) const W282_EFFECT_UPDATE_80197400: usize = 0x8019_7400;
/// `0x80272C40` - builds a temporary sequence-status record.
pub(crate) const W282_SEQ_RECORD_BUILD_80272C40: usize = 0x8027_2C40;
/// `0x80272A10` - applies one sequence control pair.
pub(crate) const W282_SEQ_CONTROL_80272A10: usize = 0x8027_2A10;
/// `0x80272D40` - releases the temporary sequence-status record.
pub(crate) const W282_SEQ_RECORD_FREE_80272D40: usize = 0x8027_2D40;

/// Calls an `(f32, u32, u32)` routine: `platform::call*` only fills GPRs.
///
/// # Safety
/// `addr` must name a routine with that argument shape.
#[inline]
pub(crate) unsafe fn w282_call_f32_2(addr: usize, value: f32, first: u32, second: u32) {
    let function = crate::platform::guest_fn!(addr, fn(f32, u32, u32));
    function(value, first, second);
}

/// Calls an `(f32, u32)` routine.
///
/// # Safety
/// `addr` must name a routine with that argument shape.
#[inline]
pub(crate) unsafe fn w282_call_f32_1(addr: usize, value: f32, first: u32) {
    let function = crate::platform::guest_fn!(addr, fn(f32, u32));
    function(value, first);
}

/// Shared acquisition body of [`cue_row_start_ranked_post_8006b330`] and [`cue_row_start_ranked_seq_control_8006b6c0`].
///
/// The two shipped bodies have the same acquisition semantics from their
/// prologues through the fade/poke block; they differ only in register
/// allocation and in the stack slots of the two seven-word query buffers
/// (`0x8006B330..` uses `r1+0x38`/`r1+0x18`, `0x8006B6C0..` uses
/// `r1+0x40`/`r1+0x20`). Both:
///
/// 1. gate on `0x8019DC90(sound_object, id)`;
/// 2. read the per-id voice cap `0x80275760(owner, id) & 0xF` (zero means two)
///    and the reuse-veto nibble `& 0xF0` through the same call;
/// 3. fill a seven-word cue query with `0x80275780(owner, id, &query)` and keep
///    its fourth word as the new row's `+0x74` value;
/// 4. walk the `0x14`-stride row table: every row whose handle's `+0x9C` id
///    matches has its `+0x74` word decremented, and the row reaching the
///    smallest decremented value is remembered (`best`); the first row with a
///    null handle is remembered (`free`) if the earlier scan sees it first;
/// 5. when the number of matching rows is below the cap, reuse `free`; when
///    the cap is reached, abort on the veto nibble, otherwise release the
///    handle of `best` through `0x80266250` and reuse that row. With no
///    matching row at all the request is rejected (`best` stays `-1`);
/// 6. stamp `+0x70` with the `r2 - 0x7488` level and `+0x74` with the query's
///    fourth word, attach the row with `0x8027B160(table, slot, id, 0)`, and
///    publish the four-word fade record `{level, 0.0, level, r2 - 0x746C}`
///    through `0x8019ECE0(record + 0x5C, &fade, flags, 0)`;
/// 7. run the three `flags`-gated pokes on the started row: bit 0 sets
///    `row + 0x6C` and pushes the level with `0x80267420` (or, when bit 0 is
///    clear, does the same only for sound-object modes 3 and `2`+`+0x10 == 3`);
///    bit 3 refills a second query record and applies its fourth word through
///    `0x80267390`; bit 1 pushes the fade record's fourth word through
///    `0x802674C0`.
///
/// The `nor` at `0x8006B57C` / `0x8006B90C` combines `flags` with the
/// `0x80196660` answer but its result is never consumed; the following
/// `rlwinm.` recomputes CR0 from `flags` alone. The shipped code therefore has
/// no `0x80196660` side condition.
///
/// # Arguments
/// - `table`: effect record whose `+0x54` word is the row count.
/// - `id`: cue id matched through every row handle's `+0x9C` word.
/// - `flags`: fade/poke mask (bits 0, 1 and 3 are tested).
///
/// # Returns
/// The started row's slot address (`table + 0x64 + 0x14 * index`), or 0.
///
/// # Side effects
/// Decrements `+0x74` on every row of `id`, may release one row handle, writes
/// the chosen row, and runs the cue/fade/stream helpers.
///
/// # Safety
/// The sound object, the cue table at `sound_system + 0x100` and the record's
/// row table must be live; `table + 0x5C` must hold the cue object.
pub(crate) unsafe fn w282_acquire_ranked(table: u32, id: u32, flags: u32) -> u32 {
    if platform::call2(
        W282_CUE_MAY_START_8019DC90,
        platform::read_u32(W282_SOUND_OBJECT_8042AE28),
        id,
    ) != 0
    {
        // observed: the shipped `beq` enters the body on a zero answer, so a
        // nonzero `0x8019DC90` result is the blocking case.
        return 0;
    }

    let sound_system = platform::read_u32(W282_SOUND_SYSTEM_8042AE08);
    let owner = PlUnk8042ae08::at(sound_system as usize).unk_100();
    let mut limit = platform::call2(W282_CUE_STATUS_80275760, owner, id) & 0x0F;
    let veto = (platform::call2(W282_CUE_STATUS_80275760, owner, id) & 0xF0) != 0;
    let mut query = crate::platform::GuestLocal::new( [0u32; 7]);
    platform::call3(
        W282_CUE_QUERY_80275780,
        owner,
        id,
        query.as_mut_ptr() as u32,
    );
    if limit == 0 {
        limit = 2;
    }

    let count = PlUnk8006b330::at(table as usize).unk_54();
    let mut rank = query[3] as i32;
    let mut best: i32 = -1;
    let mut free: i32 = -1;
    let mut active: u32 = 0;
    let mut row = table as usize;
    let mut index: i32 = 0;
    while (index as u32) < count {
        let handle = PlUnk8006b330Row::at(row).unk_64();
        if handle != 0 {
            if id == PlUnkSnd9c::at(handle as usize).unk_9c() {
                let remaining = PlUnk8006b330Row::at(row).unk_74().wrapping_sub(1);
                active = active.wrapping_add(1);
                PlUnk8006b330Row::at(row).set_unk_74(remaining);
                if rank > remaining as i32 {
                    rank = remaining as i32;
                    best = index;
                }
            }
        } else if free < 0 {
            free = index;
        }
        row += 0x14;
        index += 1;
    }

    let mut selected: i32;
    if (active & 0xFFFF) < (limit & 0xFF) {
        selected = free;
    } else if veto {
        selected = -1;
    } else if best >= 0 {
        let handle = crate::game::layouts::PlUnk8006b330Row::at(table as usize + best as usize * 0x14).unk_64();
        if handle != 0 {
            platform::call2(W282_RELEASE_80266250, handle, 0);
        }
        selected = best;
    } else {
        // No row of this id: `best` is still -1, so the shipped code rejects.
        selected = best;
    }

    if selected < 0 || (selected as u32) >= count {
        selected = -1;
    } else {
        let row = table as usize + selected as usize * 0x14;
        PlUnk8006b330Row::at(row).set_unk_70(platform::read_f32(F32_8042BBF8_D).to_bits());
        PlUnk8006b330Row::at(row).set_unk_74(query[3]);
    }
    if selected < 0 {
        return 0;
    }

    let row = table as usize + selected as usize * 0x14;
    let slot = (row + 0x64) as u32;
    if slot == 0 {
        return 0;
    }
    platform::call4(W282_ROW_ATTACH_8027B160, table, slot, id, 0);
    if ActUnkW282AcquireRankedSlot::at(slot as usize).unk_0() == 0 {
        return 0;
    }

    let level = platform::read_f32(F32_8042BBF8_D);
    let fade = crate::platform::GuestLocal::new( [level, 0.0f32, level, platform::read_f32(W282_F32_8042BC14)]);
    platform::call4(
        W282_CUE_FADE_8019ECE0,
        PlUnk8006b330::at(table as usize).unk_5c(),
        fade.as_ptr() as u32,
        flags,
        0,
    );

    if ActUnkW282AcquireRankedSlot::at(slot as usize).unk_0() != 0 {
        let handle = ActUnkW282AcquireRankedSlot::at(slot as usize).unk_0();
        let target = if handle != 0 {
            PlUnkSnd9c::at(handle as usize).unk_9c()
        } else {
            0xFFFF_FFFF
        };
        // Dead in the shipped code: see the `nor` note above.
        let _ = platform::call2(W282_CUE_ID_80196660, sound_system, target);

        let apply_level = if flags & 1 != 0 {
            true
        } else {
            let object = platform::read_u32(W282_SOUND_OBJECT_8042AE28) as usize;
            let mode = PlUnk8042ae28::at(object).unk_14();
            mode == 3 || (mode == 2 && PlUnk8042ae28::at(object).unk_10() == 3)
        };
        if apply_level {
            PlUnk8006b330Row::at(row).set_unk_6c((fade[0]).to_bits());
            let stream = ActUnkW282AcquireRankedSlot::at(slot as usize).unk_0();
            if stream != 0 {
                w282_call_f32_2(W282_STREAM_LEVEL_80267420, fade[0], stream, 0);
            }
        }

        if flags & 8 != 0 {
            let handle = ActUnkW282AcquireRankedSlot::at(slot as usize).unk_0();
            let target = if handle != 0 {
                PlUnkSnd9c::at(handle as usize).unk_9c()
            } else {
                0xFFFF_FFFF
            };
            let mut extra = crate::platform::GuestLocal::new( [0u32; 7]);
            platform::call3(
                W282_CUE_QUERY_80275780,
                owner,
                target,
                extra.as_mut_ptr() as u32,
            );
            // `fade[1]` is always zero here, so both arms pass `extra[3]`;
            // the shipped code re-tests its sign and would add it when
            // negative.
            let offset = fade[1] as i32;
            let stream = ActUnkW282AcquireRankedSlot::at(slot as usize).unk_0();
            if offset < 0 {
                if stream != 0 {
                    platform::call2(
                        W282_STREAM_WORD_80267390,
                        stream,
                        extra[3].wrapping_add(offset as u32),
                    );
                }
            } else if stream != 0 {
                platform::call2(W282_STREAM_WORD_80267390, stream, extra[3]);
            }
        }

        if flags & 2 != 0 {
            let stream = ActUnkW282AcquireRankedSlot::at(slot as usize).unk_0();
            if stream != 0 {
                w282_call_f32_1(W282_STREAM_LEVEL2_802674C0, fade[3], stream);
            }
        }
    }

    slot
}

/// Shared acquisition body of [`cue_row_start_tagged_post_8006bba0`] and [`cue_row_start_tagged_seq_control_8006bdb0`].
///
/// `0x8006BBA0..0x8006BC50` and `0x8006BDB0..0x8006BE68` are equal apart from
/// register numbers. Both gate on `0x8019DC90(sound_object, id)`, then:
///
/// 1. take the first row whose handle is non-null, whose `+0x9C` id equals
///    `id`, and whose `+0x68` tag equals the caller's third word;
/// 2. if none matches, read the per-id cap `0x80275760(owner, id) & 0xF`
///    (zero means four), count the rows of `id`, and reject when the count
///    reaches the cap;
/// 3. otherwise take the first row with a null handle, store the tag at
///    `+0x68` when non-zero and the `r2 - 0x7488` level at `+0x70`;
/// 4. attach the row with `0x8027B1C0(table, slot, id, 0)` and publish it with
///    `0x80196190(sound_system, slot, parameter)`.
///
/// # Arguments
/// - `table`: effect record whose `+0x54` word is the row count.
/// - `id`: cue id matched through every row handle's `+0x9C` word.
/// - `tag`: row tag compared with `+0x68` and stored on a new row.
/// - `parameter`: forwarded to `0x80196190` as the cue/stream argument.
///
/// # Returns
/// The started row's slot address, or 0 when the cue may not start, the cap is
/// reached, or the attach failed.
///
/// # Safety
/// The sound object, the cue table at `sound_system + 0x100` and the row table
/// must be live.
pub(crate) unsafe fn w282_acquire_tagged(table: u32, id: u32, tag: u32, parameter: u32) -> u32 {
    if platform::call2(
        W282_CUE_MAY_START_8019DC90,
        platform::read_u32(W282_SOUND_OBJECT_8042AE28),
        id,
    ) != 0
    {
        // observed: the shipped `beq` enters the body on a zero answer, so a
        // nonzero `0x8019DC90` result is the blocking case.
        return 0;
    }

    let count = PlUnk8006b330::at(table as usize).unk_54();
    let mut slot: u32 = 0;

    let mut row = table as usize;
    let mut index = 0u32;
    while index < count {
        let handle = PlUnk8006b330Row::at(row).unk_64();
        if handle != 0
            && id == PlUnkSnd9c::at(handle as usize).unk_9c()
            && tag != 0
            && tag == PlUnk8006b330Row::at(row).unk_68()
        {
            slot = (table as usize + index as usize * 0x14 + 0x64) as u32;
            break;
        }
        row += 0x14;
        index += 1;
    }

    if slot == 0 {
        let sound_system = platform::read_u32(W282_SOUND_SYSTEM_8042AE08);
        let owner = PlUnk8042ae08::at(sound_system as usize).unk_100();
        let mut limit = platform::call2(W282_CUE_STATUS_80275760, owner, id) & 0x0F;
        if limit == 0 {
            limit = 4;
        }

        let mut active = 0u32;
        let mut scan = table as usize;
        let mut seen = 0u32;
        let mut rejected = false;
        while seen < count {
            let handle = PlUnk8006b330Row::at(scan).unk_64();
            if handle != 0 && id == PlUnkSnd9c::at(handle as usize).unk_9c() {
                active = active.wrapping_add(1);
                if active >= limit {
                    rejected = true;
                    break;
                }
            }
            scan += 0x14;
            seen += 1;
        }

        if rejected {
            return 0;
        }

        let mut scan = table as usize;
        let mut seen = 0u32;
        while seen < count {
            if PlUnk8006b330Row::at(scan).unk_64() == 0 {
                if tag != 0 {
                    PlUnk8006b330Row::at(scan).set_unk_68(tag);
                }
                PlUnk8006b330Row::at(scan).set_unk_70(platform::read_f32(F32_8042BBF8_D).to_bits());
                slot = (scan + 0x64) as u32;
                break;
            }
            scan += 0x14;
            seen += 1;
        }
    }

    if slot == 0 {
        return 0;
    }
    platform::call4(W282_ROW_ATTACH_8027B1C0, table, slot, id, 0);
    if ActUnkW282AcquireTaggedSlot::at(slot as usize).unk_0() == 0 {
        return 0;
    }
    platform::call3(
        W282_CUE_PUBLISH_80196190,
        platform::read_u32(W282_SOUND_SYSTEM_8042AE08),
        slot,
        parameter,
    );
    slot
}

// ---------------------------------------------------------------------------
// Slot 0 / 0x80069A60 - deleting destructor of the effect record
// ---------------------------------------------------------------------------

/// Destroys the record's row table, releases the cue object, and optionally
/// frees the record itself.
///
/// With a non-null record it runs the fixed-stride destructor
/// `0x802DCA98(record + 0x64, 0x80069A00, 0x14, 0x0E)` (fourteen `0x14`-byte
/// rows, each destroyed by the shared `0x80069A00`), then
/// `0x80197380(record, 0)`, then frees the record with `0x802B9280` when the
/// caller's flag is positive. It always returns its first argument.
///
/// This is the same body as `crate::audio::ax::snd_objct_cmn_map_dtor`, which the cue-row
/// tables use; the effect record only differs in which row destructor the
/// vector holds (the same `0x80069A00` that wave 213 lane B already names
/// [`W213B_FN_80069A00`]).
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row for `0x80069A60`.
/// - Extent: `0x80069A60..0x80069AD4` (116 bytes), ending at the `bclr`; three
///   zero words follow and the next body starts at `0x80069AE0`.
/// - Table: slot 0, word `0x8030F15C` (the deleting destructor of the two
///   `0x17C`-byte records).
/// - Evidence: `work/wave282/a_dis.txt`, `work/wave282/a_contain.txt`.
///
/// # Arguments
/// - `record`: the effect record; `record + 0x64` is the fourteen-row vector.
/// - `flag`: when positive, the record block is freed after the release.
///
/// # Returns
/// `record`, the constructor-style convention.
///
/// # Side effects
/// Runs the row destructor on every non-null row, releases the cue object and
/// may free the record block.
///
/// # Safety
/// `record` must be a live effect record whose rows are non-null or null as
/// expected; the row destructor `0x80069A00` must accept `(row, 0)`.
///
/// # Confidence
/// high - the null gate, stride pair, release call and positive-flag free are
/// literal and match the already-translated `snd_objct_cmn_map_dtor`.
pub unsafe fn destroy_sound_object_rows_and_free_80069a60(record: u32, flag: i32) -> u32 {
    if record != 0 {
        platform::call4(
            W282_VECTOR_DESTROY_802DCA98,
            record.wrapping_add(0x64),
            W213B_FN_80069A00 as u32,
            0x14,
            0x0E,
        );
        platform::call2(W282_CUE_RELEASE_80197380, record, 0);
        if flag > 0 {
            platform::call1(DEALLOC_802B9280, record);
        }
    }
    record
}

// ---------------------------------------------------------------------------
// Slot 6 / 0x8006B330 - start a ranked cue row, then post it
// ---------------------------------------------------------------------------

/// Starts one cue row for `id` through the ranked acquisition body, then posts
/// it to the sequence timer.
///
/// [`w282_acquire_ranked`] holds the whole acquisition/fade body shared with
/// [`cue_row_start_ranked_seq_control_8006b6c0`]. This entry point, which the table uses for row starts that
/// do not need the sequence-control step, finishes with
/// `0x80197400(table, slot, id, state)` and returns the slot.
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row for `0x8006B330`.
/// - Extent: `0x8006B330..0x8006B6B8` (904 bytes), ending at the `bclr`; two
///   zero words follow and the next body starts at `0x8006B6C0`.
/// - Table: slot 6, word `0x8030F174`.
/// - Evidence: `work/wave282/a_dis.txt`, `work/wave282/a_contain.txt`.
///
/// # Arguments
/// - `table`: effect record whose `+0x54` word is the row count.
/// - `id`: cue id.
/// - `flags`: fade/poke mask consumed by the acquisition body.
/// - `state`: forwarded unchanged to `0x80197400` as its fourth word.
///
/// # Returns
/// The started row's slot address, or 0.
///
/// # Side effects
/// Those of [`w282_acquire_ranked`], plus one `0x80197400` post.
///
/// # Safety
/// Same requirements as [`w282_acquire_ranked`].
///
/// # Confidence
/// high - the extent is literal and the tail is a straight-line call; the
/// shared prefix was matched call-for-call against [`cue_row_start_ranked_seq_control_8006b6c0`].
pub unsafe fn cue_row_start_ranked_post_8006b330(table: u32, id: u32, flags: u32, state: u32) -> u32 {
    let slot = w282_acquire_ranked(table, id, flags);
    if slot != 0 {
        platform::call4(W282_EFFECT_UPDATE_80197400, table, slot, id, state);
    }
    slot
}

// ---------------------------------------------------------------------------
// Slot 7 / 0x8006B6C0 - start a ranked cue row, then arm its sequence control
// ---------------------------------------------------------------------------

/// Same ranked acquisition as [`cue_row_start_ranked_post_8006b330`], plus the sequence-control step.
///
/// After `0x80197400(table, slot, id, state)` the body asks
/// `0x80275770(owner, id)` whether the row is a sequence row. When it answers
/// `1`, a ten-word temporary record is built by `0x80272c40(&record, slot)`;
/// its first word is given the control pair `(0, control)` through
/// `0x80272A10`, and the record is released by `0x80272d40`. The slot is
/// returned either way.
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row for `0x8006B6C0`.
/// - Extent: `0x8006B6C0..0x8006BA8C` (972 bytes), ending at the `bclr`; one
///   zero word follows and the next body starts at `0x8006BA90`.
/// - Table: slot 7, word `0x8030F178`.
/// - Evidence: `work/wave282/a_dis.txt`, `work/wave282/a_contain.txt`.
///
/// # Arguments
/// - `table`: effect record whose `+0x54` word is the row count.
/// - `id`: cue id.
/// - `flags`: fade/poke mask consumed by the acquisition body.
/// - `control`: control word handed to `0x80272A10` for sequence rows.
/// - `state`: forwarded unchanged to `0x80197400` as its fourth word.
///
/// # Returns
/// The started row's slot address, or 0.
///
/// # Side effects
/// Those of [`w282_acquire_ranked`], the `0x80197400` post, and the temporary
/// sequence record when the row kind is 1.
///
/// # Safety
/// Same requirements as [`w282_acquire_ranked`], plus a live sequence record
/// area for `0x80272c40`/`0x80272d40`.
///
/// # Confidence
/// high - the tail order (`0x80197400` before the kind test) and both call
/// arguments are literal.
pub unsafe fn cue_row_start_ranked_seq_control_8006b6c0(
    table: u32,
    id: u32,
    flags: u32,
    control: u32,
    state: u32,
) -> u32 {
    let slot = w282_acquire_ranked(table, id, flags);
    if slot != 0 {
        platform::call4(W282_EFFECT_UPDATE_80197400, table, slot, id, state);
        let owner = crate::game::layouts::PlUnk8042ae08::at(platform::read_u32(W282_SOUND_SYSTEM_8042AE08) as usize).unk_100();
        if platform::call2(W282_CUE_KIND_80275770, owner, id) == 1 {
            let mut record = crate::platform::GuestLocal::new( [0u32; 10]);
            platform::call2(
                W282_SEQ_RECORD_BUILD_80272C40,
                record.as_mut_ptr() as u32,
                slot,
            );
            if record[0] != 0 {
                platform::call3(W282_SEQ_CONTROL_80272A10, record[0], 0, control);
            }
            platform::call1(W282_SEQ_RECORD_FREE_80272D40, record.as_mut_ptr() as u32);
        }
    }
    slot
}

// ---------------------------------------------------------------------------
// Slot 8 / 0x8006BA90 - start a cue row in the first free slot
// ---------------------------------------------------------------------------

/// Starts a cue row for `id` in the first row with a null handle.
///
/// After the `0x8019DC90(sound_object, id)` gate, the body walks the
/// `0x14`-stride rows with a `bdnz` counter. The first row whose `+0x64` handle
/// is null gets the `r2 - 0x7488` level at `+0x70`; the row is then attached
/// with `0x8027B1C0(table, slot, id, 0)`, published through
/// `0x80196190(sound_system, slot, parameter)` and posted with
/// `0x80197400(table, slot, id, state)`. A null result from the attach makes
/// the body return 0 even though the row was stamped.
///
/// Unlike the other four publishers this variant has no per-id cap, no tag
/// match and no fade record. Slot 8 is the only body that both derived
/// vtables keep: it also appears as `0x8030F128[8]` and `0x8030F0C0[8]`.
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row for `0x8006BA90`.
/// - Extent: `0x8006BA90..0x8006BB94` (260 bytes), ending at the `bclr`; three
///   zero words follow and the next body starts at `0x8006BBA0`.
/// - Table: slot 8, word `0x8030F17C`; retained at `0x8030F128[8]` and
///   `0x8030F0C0[8]`.
/// - Evidence: `work/wave282/a_dis.txt`, `work/wave282/a_vt.txt`.
///
/// # Arguments
/// - `table`: effect record whose `+0x54` word is the row count.
/// - `id`: cue id attached to the row.
/// - `parameter`: cue/stream argument forwarded to `0x80196190`.
/// - `state`: forwarded unchanged to `0x80197400` as its fourth word.
///
/// # Returns
/// The started row's slot address, or 0.
///
/// # Side effects
/// Writes the new row's level word and runs the three publish/post helpers.
///
/// # Safety
/// The sound object, the cue table and the row table must be live.
///
/// # Confidence
/// high - every store, mask and call argument is literal; the `bdnz` scan is
/// the same first-free-row shape as the cue-table publishers.
pub unsafe fn cue_row_start_first_free_8006ba90(table: u32, id: u32, parameter: u32, state: u32) -> u32 {
    if platform::call2(
        W282_CUE_MAY_START_8019DC90,
        platform::read_u32(W282_SOUND_OBJECT_8042AE28),
        id,
    ) != 0
    {
        // observed: the shipped `beq` enters the body on a zero answer, so a
        // nonzero `0x8019DC90` result is the blocking case.
        return 0;
    }

    let count = PlUnk8006b330::at(table as usize).unk_54();
    let mut slot: u32 = 0;
    let mut index = 0u32;
    while index < count {
        let row = table as usize + index as usize * 0x14;
        if PlUnk8006b330Row::at(row as usize).unk_64() == 0 {
            PlUnk8006b330Row::at(row as usize).set_unk_70(platform::read_f32(F32_8042BBF8_D).to_bits());
            slot = (row + 0x64) as u32;
            break;
        }
        index += 1;
    }

    if slot == 0 {
        return 0;
    }
    platform::call4(W282_ROW_ATTACH_8027B1C0, table, slot, id, 0);
    if ActUnk8006b330Slot::at(slot as usize).unk_0() == 0 {
        return 0;
    }
    platform::call3(
        W282_CUE_PUBLISH_80196190,
        platform::read_u32(W282_SOUND_SYSTEM_8042AE08),
        slot,
        parameter,
    );
    platform::call4(W282_EFFECT_UPDATE_80197400, table, slot, id, state);
    slot
}

// ---------------------------------------------------------------------------
// Slot 9 / 0x8006BBA0 - start a tagged cue row under the voice cap
// ---------------------------------------------------------------------------

/// Starts a cue row matched by id and tag, or allocates one under the per-id
/// voice cap, then posts it.
///
/// [`w282_acquire_tagged`] holds the whole match/cap/allocate/publish body
/// shared with [`cue_row_start_tagged_seq_control_8006bdb0`]. This entry point finishes with
/// `0x80197400(table, slot, id, state)` and returns the slot.
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row for `0x8006BBA0`.
/// - Extent: `0x8006BBA0..0x8006BDA8` (520 bytes), ending at the `bclr`; two
///   zero words follow and the next body starts at `0x8006BDB0`.
/// - Table: slot 9, word `0x8030F180`.
/// - Evidence: `work/wave282/a_dis.txt`, `work/wave282/a_contain.txt`.
///
/// # Arguments
/// - `table`: effect record whose `+0x54` word is the row count.
/// - `id`: cue id.
/// - `tag`: row tag compared with `+0x68` and stored on a new row.
/// - `parameter`: cue/stream argument forwarded to `0x80196190`.
/// - `state`: forwarded unchanged to `0x80197400` as its fourth word.
///
/// # Returns
/// The started row's slot address, or 0.
///
/// # Side effects
/// Those of [`w282_acquire_tagged`], plus one `0x80197400` post.
///
/// # Safety
/// Same requirements as [`w282_acquire_tagged`].
///
/// # Confidence
/// high - the extent is literal and the tail is a straight-line call; the
/// shared prefix was matched call-for-call against [`cue_row_start_tagged_seq_control_8006bdb0`].
pub unsafe fn cue_row_start_tagged_post_8006bba0(
    table: u32,
    id: u32,
    tag: u32,
    parameter: u32,
    state: u32,
) -> u32 {
    let slot = w282_acquire_tagged(table, id, tag, parameter);
    if slot != 0 {
        platform::call4(W282_EFFECT_UPDATE_80197400, table, slot, id, state);
    }
    slot
}

// ---------------------------------------------------------------------------
// Slot 10 / 0x8006BDB0 - tagged row start with two sequence control pairs
// ---------------------------------------------------------------------------

/// Same tagged acquisition as [`cue_row_start_tagged_post_8006bba0`], plus a two-pair sequence
/// control step before the post.
///
/// When `0x80275770(owner, id)` answers `1`, a ten-word temporary record is
/// built by `0x80272c40(&record, slot)` and its first word receives both
/// `(0, control)` and `(1, sign_extend_16(tag))` through `0x80272A10`; the
/// record is then released by `0x80272d40`. Finally the row is posted with
/// `0x80197400(table, slot, id, state)` and the slot is returned. Unlike
/// [`cue_row_start_ranked_seq_control_8006b6c0`] the sequence step runs *before* the post.
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row for `0x8006BDB0`.
/// - Extent: `0x8006BDB0..0x8006C01C` (620 bytes), ending at the `bclr`; one
///   zero word follows and the next body starts at `0x8006C020`.
/// - Table: slot 10, word `0x8030F184`.
/// - Evidence: `work/wave282/a_dis.txt`, `work/wave282/a_contain.txt`.
///
/// # Arguments
/// - `table`: effect record whose `+0x54` word is the row count.
/// - `id`: cue id.
/// - `tag`: row tag compared with `+0x68` and stored on a new row.
/// - `parameter`: cue/stream argument forwarded to `0x80196190`.
/// - `control`: control word of the first `0x80272A10` pair.
/// - `state`: forwarded unchanged to `0x80197400` as its sixth word.
///
/// # Returns
/// The started row's slot address, or 0.
///
/// # Side effects
/// Those of [`w282_acquire_tagged`], the temporary sequence record, and the
/// `0x80197400` post.
///
/// # Safety
/// Same requirements as [`w282_acquire_tagged`], plus a live sequence record
/// area for `0x80272c40`/`0x80272d40`.
///
/// # Confidence
/// high - both `0x80272A10` calls and the `extsh` of the tag are literal; the
/// order (sequence step, then post) is taken from the instruction stream.
pub unsafe fn cue_row_start_tagged_seq_control_8006bdb0(
    table: u32,
    id: u32,
    tag: u32,
    parameter: u32,
    control: u32,
    state: u32,
) -> u32 {
    let slot = w282_acquire_tagged(table, id, tag, parameter);
    if slot == 0 {
        return 0;
    }

    let owner = crate::game::layouts::PlUnk8042ae08::at(platform::read_u32(W282_SOUND_SYSTEM_8042AE08) as usize).unk_100();
    if platform::call2(W282_CUE_KIND_80275770, owner, id) == 1 {
        let mut record = crate::platform::GuestLocal::new( [0u32; 10]);
        platform::call2(
            W282_SEQ_RECORD_BUILD_80272C40,
            record.as_mut_ptr() as u32,
            slot,
        );
        if record[0] != 0 {
            platform::call3(W282_SEQ_CONTROL_80272A10, record[0], 0, control);
        }
        if record[0] != 0 {
            platform::call3(
                W282_SEQ_CONTROL_80272A10,
                record[0],
                1,
                (tag as u16 as i16) as u32,
            );
        }
        platform::call1(W282_SEQ_RECORD_FREE_80272D40, record.as_mut_ptr() as u32);
    }

    platform::call4(W282_EFFECT_UPDATE_80197400, table, slot, id, state);
    slot
}

// ===========================================================================
// Wave 213, lane C: the stage-music / sound-sequence state accessors,
// `0x8006A200..0x8006A4A4`
// ===========================================================================
//
// Ten bodies from one contiguous main.dol band. They are the small-data
// accessors of the "music id" controller that `0x8006A110` resets and
// `0x8006A130` refreshes from the sound system:
//
// | address | body | role |
// |---|---|---|
// | `0x8006A200` | [`d_audio_is_bgm_accent_sign`] | `(flag_byte & mask) != 0` |
// | `0x8006A230` | [`d_audio_get_bgm_tempo`] | read the `u16` music id |
// | `0x8006A240` | [`d_audio_set_main_bgm_no`] | write the companion `u32` |
// | `0x8006A250` | [`d_audio_get_main_bgm_no`] | read the companion `u32` |
// | `0x8006A260` | [`d_audio_set_bgm_mode`] | write the third state word |
// | `0x8006A270` | [`d_audio_get_bgm_mode`] | read the third state word |
// | `0x8006A280` | [`d_audio_boot`] | drive mode `0` and latch "controller on" |
// | `0x8006A2B0` | [`d_audio_request_start_scene`] | filter an incoming request id, then latch it |
// | `0x8006A320` | [`d_audio_execute`] | per-frame music/driver update |
// | `0x8006A3F0` | [`d_audio_cvt_snd_objct_pos`] | world point -> normalised scene rectangle |
//
// All ten are `r13`/`r2` small-data code: Ghidra's decompiler never saw the SDA
// base load, so every export prints `*(... *)(unaff_r13 + -0xNNNN)` instead of
// an address. The bases are the ones this module already fixes
// (`r13 = 0x8042F680`, `r2 = 0x80433080`), so
//
// | global | bias | role |
// |---|---|---|
// | `0x8042792E` | `r13 - 0x7D52` | `u16` music/sequence id (reset to `120`) |
// | `0x80427930` | `r13 - 0x7D50` | `u32` companion word, only this accessor pair |
// | `0x80427934` | `r13 - 0x7D4C` | `u16` last committed request (`0x8006A620`) |
// | `0x8042793C` | `r13 - 0x7D44` | `u16` latched request (`0x8006A2B0`) |
// | `0x80429D6A` | `r13 - 0x5916` | `u8` feature/flag byte, bitmask-tested |
// | `0x80429D6C` | `r13 - 0x5914` | `u32` third state word |
// | `0x80429D70` | `r13 - 0x5910` | `u8` "sound driver started" latch |
// | `0x80429D7C` | `r13 - 0x5904` | `u8` "controller enabled" latch |
// | `0x80429E00` | `r13 - 0x5880` | scene rectangle object (already `W22_SCENE_80429E00`) |
// | `0x8042A298` | `r13 - 0x53E8` | object probed by `0x80107850` |
// | `0x8042A488` | `r13 - 0x51F8` | UI/event table (already `W18_UI_8042A488`) |
// | `0x8042A4A8` | `r13 - 0x51D8` | game-sound object (already `W74_SOUND_8042A4A8`) |
//
// The byte cluster `0x80429D69/6A/6B` is written together by `0x8006A110`
// (as `0`, `0`, `0`) and by `0x8006A130` from `0x80196820`/`0x80196830`/
// `0x801969B0` on the sound object, and overridden from a byte of
// `0x803741D0 + 0xA0` when `0x801021B0` is non-zero; `0x8006A200` and its
// sibling `0x8006A1F0` are the readers of the middle byte `0x80429D6A`.
//
// ## Size check
//
// `functions.tsv` (`main-gb`, the value the lane checker compares against) and
// the real extent from the prologue to the closing `blr`:
//
// | address | tsv | prologue | `blr` at | real extent |
// |---|---|---|---|---|
// | `0x8006A200` | 24 | none | `0x8006A214` | `0x18` = 24 |
// | `0x8006A230` | 8 | none | `0x8006A234` | `0x08` = 8 |
// | `0x8006A240` | 8 | none | `0x8006A244` | `0x08` = 8 |
// | `0x8006A250` | 8 | none | `0x8006A254` | `0x08` = 8 |
// | `0x8006A260` | 8 | none | `0x8006A264` | `0x08` = 8 |
// | `0x8006A270` | 8 | none | `0x8006A274` | `0x08` = 8 |
// | `0x8006A280` | 44 | 16 | `0x8006A2A8` | `0x2C` = 44 |
// | `0x8006A2B0` | 112 | 20 | `0x8006A31C` | `0x70` = 112 |
// | `0x8006A320` | 196 | 16 | `0x8006A3E0` | `0xC4` = 196 |
// | `0x8006A3F0` | 180 | 64 | `0x8006A4A0` | `0xB4` = 180 |
//
// None of the six tiny bodies is a 16/20-byte prologue artefact: each is a
// literal `li`/`lwz`/`lhz`/`lbz`/`stw`/`sth`/`stb` sequence closed by `blr`
// (the four "getter/setter" pairs are one instruction plus `blr`). Every size
// matches `functions.tsv` exactly. New constants are suffixed `_C`.

// ---------------------------------------------------------------------------
// Lane-C SDA addresses and callees
// ---------------------------------------------------------------------------

/// `u16` music/sequence id at `0x8042792E` (`r13 - 0x7D52`).
///
/// `// observed:` `0x8006A110` stores `120` (`li r3,120` + `sth`), `0x8006A130`
/// stores `0x80196690(sound)` and falls back to `120` when that returns `0`,
/// and `0x8006A320` compares the neighbouring request slot against `0x2EE`.
pub(crate) const W213C_MUSIC_ID_8042792E_C: usize = 0x8042_792E;

/// `u32` companion word at `0x80427930` (`r13 - 0x7D50`).
///
/// `// inferred:` no other exported body reads or writes it; `0x8006A240` and
/// `0x8006A250` are the only accessors, so the role stays "opaque word stored
/// beside the music state".
pub(crate) const W213C_MUSIC_AUX_80427930_C: usize = 0x8042_7930;

/// `u16` last committed request at `0x80427934` (`r13 - 0x7D4C`), written by
/// `0x8006A620` and tested against `5` by [`d_audio_execute`].
pub(crate) const W213C_MUSIC_COMMITTED_80427934_C: usize = 0x8042_7934;

/// `u16` latched request at `0x8042793C` (`r13 - 0x7D44`).
///
/// `// observed:` `0x8006A2B0` writes it, `0x8006A320` tests it against `0x2EE`
/// (the "none"/idle value) and rewrites it to `0x2EE` after tearing down.
pub(crate) const W213C_MUSIC_REQUEST_8042793C_C: usize = 0x8042_793C;

/// `u8` flag byte at `0x80429D6A` (`r13 - 0x5916`), the middle of the three
/// bytes `0x8006A110` clears and `0x8006A130` refreshes from the sound system.
pub(crate) const W213C_MUSIC_FLAG_80429D6A_C: usize = 0x8042_9D6A;

/// `u32` third state word at `0x80429D6C` (`r13 - 0x5914`).
///
/// `// inferred:` the accessor pair [`d_audio_set_bgm_mode`]/[`d_audio_get_bgm_mode`] is the only
/// user; [`d_audio_execute`] treats a zero value as "consumed".
pub(crate) const W213C_MUSIC_WORD_80429D6C_C: usize = 0x8042_9D6C;

/// `u8` "sound driver started" latch at `0x80429D70` (`r13 - 0x5910`).
///
/// `// observed:` [`d_audio_execute`] sets it to `1` and calls `0x80069580`, or
/// clears it and calls `0x80069590`, and each callee tail-calls one sound-system
/// entry with the `0x8042A4A8` object.
pub(crate) const W213C_DRIVER_STARTED_80429D70_C: usize = 0x8042_9D70;

/// `u8` "controller enabled" latch at `0x80429D7C` (`r13 - 0x5904`).
///
/// `// observed:` [`d_audio_boot`] sets it to `1`; [`d_audio_execute`] returns
/// immediately while it is `0`. `0x800E4820` is a bare thunk to
/// [`d_audio_execute`], so this byte is the per-frame on/off switch.
pub(crate) const W213C_CONTROLLER_ON_80429D7C_C: usize = 0x8042_9D7C;

/// Object probed by `0x80107850`, at `0x8042A298` (`r13 - 0x53E8`).
///
/// `// observed:` the callee is literally `lbz r3,4(r3)`; a zero byte means the
/// object is idle and the driver latch is dropped.
pub(crate) const W213C_PROBE_8042A298_C: usize = 0x8042_A298;

/// `0x8006A110` - reset the music controller (`id = 120`, three flag bytes `0`).
pub(crate) const W213C_RESET_8006A110_C: usize = 0x8006_A110;
/// `0x8006A6A0` - `0x8019B660(sound, mode)`, then store `mode` at `0x80427938`.
pub(crate) const W213C_SET_MODE_8006A6A0_C: usize = 0x8006_A6A0;

/// `0x8019B560` - tear down the sound object (`object + 0x14` selects the path).
pub(crate) const W213C_SOUND_TEARDOWN_8019B560_C: usize = 0x8019_B560;
/// `0x80107850` - the object probe used by [`d_audio_execute`]; it returns the
/// zero-extended byte at `object + 4` (`lbz r3,4(r3)` + `blr`).
pub(crate) const W213C_PROBE_CALL_80107850_C: usize = 0x8010_7850;

/// `0x80069580` - tail-call `0x8019CE70(sound)`.
pub(crate) const W213C_DRIVER_START_80069580_C: usize = 0x8006_9580;
/// `0x80069590` - tail-call `0x8019CEF0(sound)`.
pub(crate) const W213C_DRIVER_STOP_80069590_C: usize = 0x8006_9590;

/// `0x80082240` - `(f32 x, u32 scene) -> f32`, the scene's left edge (the
/// staged "wrap" adjustment lives inside the callee).
pub(crate) const W213C_EDGE_QUERY_80082240_C: usize = 0x8008_2240;
/// `0x800B30E0` - `() -> f32`, `scene[0x3C] - scene[0x44] * 0.5f`.
pub(crate) const W213C_VERTICAL_CENTRE_800B30E0_C: usize = 0x800B_30E0;

/// `0.5f` at `0x8042BBFC` (`r2 - 0x7484`), the "half width" scale of
/// [`d_audio_cvt_snd_objct_pos`]. `// observed:` the word is `0x3F000000`.
pub(crate) const W213C_HALF_C: f32 = 0.5;
/// `2.0f` at `0x8042BC00` (`r2 - 0x7480`), the normalised-coordinate scale.
/// `// observed:` the word is `0x40000000`.
pub(crate) const W213C_TWO_C: f32 = 2.0;

// ---------------------------------------------------------------------------
// Lane-C float call helpers
//
// `platform::call*` only passes integer registers. These two callees take or
// return `f1` as a *single*, which the decompiler prints as `double`; the
// disassembly is unambiguous (`fmr f29,f1` on entry, `fadds`/`fsubs` inside,
// `fmr f1,f30` before `blr`), so the lane models them as `f32`.
// ---------------------------------------------------------------------------

/// Calls `(f32, u32) -> f32`.
///
/// # Safety
/// `addr` must be an entry point with that exact shape and `owner` live.
pub(crate) unsafe fn w213c_call_f32_owner(addr: usize, value: f32, owner: u32) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, u32) -> f32);
    function(value, owner)
}

/// Calls `() -> f32`.
///
/// # Safety
/// `addr` must be an argument-less entry point with that exact shape.
pub(crate) unsafe fn w213c_call0_f32(addr: usize) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn() -> f32);
    function()
}

// ===========================================================================
// Wave 213, lane D - the screen projection and sound-state cluster
// `0x8006A4B0..0x8006A988`
// ===========================================================================
//
// Ten bodies from the same run:
//
// * `0x8006A4B0` - the world-to-screen projection used by every caller that
//   keeps a two-float stack record (it is referenced across the crate as a
//   "two-word record builder");
// * `0x8006A5E0` - build the pair of swapped two-float vectors and hand them
//   to `0x800F9EA0`;
// * `0x8006A620` - the state setter, with the `5 -> 5` re-trigger;
// * `0x8006A6A0` - publish the current sound id and forward it;
// * `0x8006A6F0` - start the sound source from the descriptor at
//   `0x8006A6E0` and store its handle;
// * `0x8006A730` - two-argument forwarder to `0x8019B880`;
// * `0x8006A760` - release a finished handle and report "no source" state;
// * `0x8006A7D0` / `0x8006A7F0` - set / clear one bit of the request-mask
//   byte;
// * `0x8006A830` - the per-frame request/pause state machine.
//
// `functions.tsv` (`main-gb`, canonical for the lane checker) reports
// 180/64/128/56/52/20/112/28/32/344 bytes. Every size was re-checked against
// the prologue and the `blr`/tail branch: `0x8006A560` (180, exact),
// `0x8006A61C` (64, exact), `0x8006A6A0` (128, exact), `0x8006A6D4` (56,
// exact), `0x8006A720` (52, exact), the tail `b` at `0x8006A740` (20, exact),
// `0x8006A7D0` (112, exact), `0x8006A7E8` (28, exact), `0x8006A80C` (32,
// exact) and `0x8006A984` (344, exact). Each body ends on the `blr` exactly
// four bytes before the next table entry (or, for `0x8006A730`, on the tail
// branch), so no table value here is a prologue artefact.
//
// SDA bases are the module's usual `r13 = 0x8042F680` and
// `r2 = 0x80433080`. The scene object at `r13 - 0x5880` is the module's
// existing [`W22_SCENE_80429E00`]; the sound object at `r13 - 0x51D8` is
// [`W74_SOUND_8042A4A8`]; the table at `r13 - 0x51F8` is
// [`W92_EFFECT_TABLE_8042A488`]. All three are reused, not redefined.
//
// `0x8006A6F0` calls `0x8016B950`, which is only `b 0x8016B8D0`; Ghidra
// reports it as `thunk_FUN_8016b8d0`. The call target word is kept literally.

// ---------------------------------------------------------------------------
// Callees and data outside this lane (called/read by address; not translated
// here).
// ---------------------------------------------------------------------------

/// `0x80082240` - the scene's edge-margin query `(value: f32, scene) -> f32`.
///
/// `// observed:` the body loads `scene + 0x38`, compares a global mode word
/// and returns a single-precision value in `f1`; the caller in
/// [`d_audio_cvt_snd_objct_pos_8006a4b0`] passes the source X and the scene pointer.
pub(crate) const FN_80082240_D: usize = 0x8008_2240;

/// `0x800B30E0` - no-argument vertical centre query, `() -> f32`.
///
/// `// observed:` it is literally
/// `scene->0x3C - scene->0x44 * *(r2 - 0x6B08)` with `scene` from
/// [`W22_SCENE_80429E00`].
pub(crate) const FN_800B30E0_D: usize = 0x800B_30E0;

/// `0x800F9EA0` - builds a transform from two two-float vectors:
/// `(a, b, &vec1, &vec2)`.
pub(crate) const FN_800F9EA0_D: usize = 0x800F_9EA0;

/// `0x8016B950` - `b 0x8016B8D0`: opens the descriptor at its first argument
/// against the word at its second. Ghidra calls it `thunk_FUN_8016b8d0`.
pub(crate) const FN_8016B950_D: usize = 0x8016_B950;

/// `0x8016B7E0` - releases one opened descriptor `(handle)`.
pub(crate) const FN_8016B7E0_D: usize = 0x8016_B7E0;

/// `0x8019B660` - selects one sound id on the game-sound object
/// `(sound_object, id)`.
pub(crate) const FN_8019B660_D: usize = 0x8019_B660;

/// `0x8019B880` - two-argument sound command `(sound_object, a, b)`.
pub(crate) const FN_8019B880_D: usize = 0x8019_B880;

/// `0x8019B9F0` - `li r3,1; blr`, i.e. always `1`. Kept as a call because the
/// original makes it.
pub(crate) const FN_8019B9F0_D: usize = 0x8019_B9F0;

/// `0x8019C670` - one branch of the sound enable edge (`sound_object`).
pub(crate) const FN_8019C670_D: usize = 0x8019_C670;

/// `0x8019C730` - the other branch of the sound enable edge (`sound_object`).
pub(crate) const FN_8019C730_D: usize = 0x8019_C730;

/// `0x8019C7F0` - accepts a new non-zero request mask (`sound_object`).
pub(crate) const FN_8019C7F0_D: usize = 0x8019_C7F0;

/// `0x8019C880` - drops the request (`sound_object`).
pub(crate) const FN_8019C880_D: usize = 0x8019_C880;

/// `0x80195380` - `(object, id, flag)` sound/stream helper.
pub(crate) const FN_80195380_D: usize = 0x8019_5380;

/// `0x80109340` - returns the current game-mode object; `+0x1D0` is compared
/// against `2`.
pub(crate) const FN_80109340_D: usize = 0x8010_9340;

/// `0x8006A9A0` - the "transition finished" predicate.
pub(crate) const FN_8006A9A0_D: usize = 0x8006_A9A0;

/// `0x80069610` - returns the id the state setter forwards to
/// [`d_audio_fun_8006a6a0`].
pub(crate) const FN_80069610_D: usize = 0x8006_9610;

/// `0x800695F0` - enters the paused state.
pub(crate) const FN_800695F0_D: usize = 0x8006_95F0;

/// `0x80069600` - leaves the paused state.
pub(crate) const FN_80069600_D: usize = 0x8006_9600;

/// `0x8006A250` - first argument of the `5 -> 5` re-trigger.
pub(crate) const FN_8006A250_D: usize = 0x8006_A250;

/// `0x8006A270` - second argument of the `5 -> 5` re-trigger; only its
/// zero/non-zero result is used.
pub(crate) const FN_8006A270_D: usize = 0x8006_A270;

/// `0x8006A6E0` - eight-byte descriptor handed to `0x8016B950` by
/// [`d_audio_load_scene_snd`]. `// unknown:` its contents; the body only passes the
/// address.
pub(crate) const DAT_8006A6E0_D: usize = 0x8006_A6E0;

/// `0x80427934` (`r13 - 0x7D4C`) - `u16` last published state.
pub(crate) const DAT_80427934_D: usize = 0x8042_7934;

/// `0x80427938` (`r13 - 0x7D48`) - `u32` current sound id.
pub(crate) const DAT_80427938_D: usize = 0x8042_7938;

/// `0x80429D80` (`r13 - 0x5900`) - `u32` open descriptor handle; zero means
/// "no source".
pub(crate) const DAT_80429D80_D: usize = 0x8042_9D80;

/// `0x80429D84` (`r13 - 0x58FC`) - request-mask byte written by
/// [`d_audio_pause_move`] / [`d_audio_pause_off_move`].
pub(crate) const DAT_80429D84_D: usize = 0x8042_9D84;

/// `0x80429D85` (`r13 - 0x58FB`) - previous frame's mask.
pub(crate) const DAT_80429D85_D: usize = 0x8042_9D85;

/// `0x80429D86` (`r13 - 0x58FA`) - mask from two frames ago.
pub(crate) const DAT_80429D86_D: usize = 0x8042_9D86;

/// `0x80429D74` (`r13 - 0x590C`) - accepted request mask (zero = idle).
pub(crate) const DAT_80429D74_D: usize = 0x8042_9D74;

/// `0x80429D78` (`r13 - 0x5908`) - second request word, cleared with the
/// mask.
pub(crate) const DAT_80429D78_D: usize = 0x8042_9D78;

/// `0x80429D71` (`r13 - 0x590F`) - paused byte.
pub(crate) const DAT_80429D71_D: usize = 0x8042_9D71;

/// `0x8042BBF8` (`r2 - 0x7488`) - first component of the pair built by
/// [`d_audio_cvt_snd_objct_pos_cs`]. `// unknown:` the value; the body only copies it.
pub(crate) const F32_8042BBF8_D: usize = 0x8042_BBF8;

/// `0x8042BBFC` (`r2 - 0x7484`) - X scale applied to the scene width in
/// [`d_audio_cvt_snd_objct_pos_8006a4b0`]. `// unknown:` the value.
pub(crate) const F32_8042BBFC_D: usize = 0x8042_BBFC;

/// `0x8042BC00` (`r2 - 0x7480`) - common multiplier of both projected
/// coordinates in [`d_audio_cvt_snd_objct_pos_8006a4b0`]. `// unknown:` the value.
pub(crate) const F32_8042BC00_D: usize = 0x8042_BC00;

/// `0x8042BC10` (`r2 - 0x7470`) - second component of the pair built by
/// [`d_audio_cvt_snd_objct_pos_cs`]. `// unknown:` the value.
pub(crate) const F32_8042BC10_D: usize = 0x8042_BC10;

/// `0x8042C578` (`r2 - 0x6B08`) - vertical centring factor used by
/// `0x800B30E0`. `// unknown:` the value.
pub(crate) const F32_8042C578_D: usize = 0x8042_C578;

// ---------------------------------------------------------------------------
// f32 call helpers (the module's `platform::call*` helpers only carry words)
// ---------------------------------------------------------------------------

/// Calls `(f32, u32) -> f32`; used for the scene query in [`d_audio_cvt_snd_objct_pos_8006a4b0`].
///
/// `// observed:` `0x80082240` reads its scalar from `f1` with `fmr`/`fadds`/
/// `fsubs`, so the argument and result really are single precision.
///
/// # Safety
/// `addr` must be that entry point and `owner` live.
#[inline]
pub(crate) unsafe fn w213d_call_f32_owner(addr: usize, value: f32, owner: u32) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, u32) -> f32);
    function(value, owner)
}

/// Calls `() -> f32`; used for the vertical centre query in
/// [`d_audio_cvt_snd_objct_pos_8006a4b0`].
///
/// # Safety
/// `addr` must be a no-argument entry point returning `f32`.
#[inline]
pub(crate) unsafe fn w213d_call0_f32(addr: usize) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn() -> f32);
    function()
}

// ===========================================================================
// Wave 213, lane E - the `0x8006A9A0` sound-idle leaf, the five-slot effect-id
// table (`0x8006C0E0`/`0x8006C120`), the `dBase_c`-derived constructor/
// destructor pair (`0x8006C420`/`0x8006C490`), the registry-lookup wrapper
// (`0x8006C500`) and the two virtual predicates with their branch thunks
// (`0x8006C540`, `0x8006C570`, `0x8006C580`, `0x8006C5B0`).
//
// The family in the `0x8006C4xx`/`0x8006C5xx` run is the non-actor `dBase_c`
// subclass whose vtable sits at `0x8030F1D8`. The words in
// `work/dol/main.elf` at that address start with two zero words and then hold
// the slots these bodies fill:
//
// | slot | target | role |
// |---:|---|---|
// | `+0x0C` | `0x8006C540` | [`d_base_pre_create`] |
// | `+0x10` | `0x8006C570` | [`d_base_post_create`] |
// | `+0x18` | `0x8006C580` | [`d_base_pre_delete`] |
// | `+0x1C` | `0x8006C5B0` | [`d_base_post_delete`] |
// | `+0x48` | `0x8006C490` | [`d_base_dtor`] (the destructor) |
// | `+0x4C` | `0x8006C660` | returns the class-name string `0x8030F1B8` |
//
// `0x8030F1B8` is the Shift-JIS debug name `ãã®ä»–(dBase_cç¶™æ‰¿ã®éžã‚¢ã‚¯ã‚¿ãƒ¼)`
// ("other - a non-actor derived from dBase_c"), which is why the constructor
// can store a virtual `+0x4C` result in `+0x68` and treat it as text.
//
// All ten bodies were re-disassembled from `work/dol/main.elf`; the raw word is
// quoted wherever the Ghidra export dropped an argument (`0x80162D00`,
// `0x80161AD0`, `0x80161EF0`) or the callee's type.
// ===========================================================================

/// `0x8030F1D8` - the class vtable installed at `+0x60` by [`d_base_ctor`].
///
/// `// observed:` the five words at `0x8030F1D8..0x8030F1EB` are `0`, `0`,
/// `0x80161D80`, `0x8006C540`, `0x8006C570`, so the first two slots are unused
/// and slot `+0x0C` is this lane's first predicate. The same vtable's `+0x48`
/// is the destructor [`d_base_dtor`] and `+0x4C` is `0x8006C660`, which returns
/// the class-name string at `0x8030F1B8`.
pub(crate) const VTABLE_D_BASE: usize = 0x8030_F1D8;

// ===========================================================================
// Wave 213 lane F - the 0x8006C5C0..0x8006C894 object-family cluster
// ===========================================================================
//
// Ten bodies that all belong to the same small class family whose two vtables
// sit next to each other in `main.dol` data:
//
// * `0x8030F1D8` - the base vtable installed by the base constructor
//   `0x8006C420`, whose method slots are the `0x80161D80..0x801628B0` shared
//   display-object implementations interleaved with this cluster's own
//   `0x8006C540..0x8006C660` overrides.
// * `0x8030F228` - the derived vtable installed by the constructor translated
//   below (`0x8006C6D0`) and restored by its destructor (`0x8006C7F0`). It
//   overrides the predicate slots with the `0x8006C870..0x8006CA40` run and
//   keeps slot `+0x4C` = `0x8006C660`, the class-descriptor getter.
//
// The family name is visible in the data the descriptor getter returns:
// `0x8030F1B8 + 0xA` is the ASCII run `Base_c`. The class keeps an intrusive
// doubly-linked list node at `+0x70` (`{prev, next, owner}`), is registered in
// the SDA list `0x80429DA0`, copies two `float[3]`/`int16[3]` pairs out of SDA
// pointers at construction, and looks its behaviour word up in the module
// descriptor table published at `0x8042A3B8`.
//
// Every size below was re-derived from the prologue and the closing `blr`.
// Eight match `work/ghidra/main-gb/export/functions.tsv` exactly; the two
// functions `0x8006C5C0` and `0x8006C610` end 4 bytes before the tsv slot
// boundary (60/56 real bytes against the tsv's 64/56), and the three 4-byte
// `b` thunks are the tsv's 4. New constants are prefixed `W213F_` (lane F);
// existing module constants (`W72_HEAP_FREE_80162920`,
// `FN_ADD_LAST_LINE_NODE`, `call0_u32`, `read_f32`, `write_f32`) are reused
// rather than redeclared.

// ---------------------------------------------------------------------------
// Addresses and field offsets used below
// ---------------------------------------------------------------------------

/// `0x8030F228` (`DAT_8030f228`) - the derived class vtable written at `+0x60`
/// by the constructor and restored by the destructor.
pub(crate) const VTABLE_D_BASE_ACTOR: u32 = 0x8030_F228;

/// `0x8030F1B8` (`DAT_8030f1b8`) - static class descriptor returned by
/// [`d_base_get_kind_string`]; `+0xA` holds the ASCII name `Base_c`.
pub(crate) const KIND_STRING_D_BASE: usize = 0x8030_F1B8;

/// `0x80429DA0` (`r13 - 0x58E0`, `DAT_80429da0`) - head/tail pair of the
/// intrusive list every instance is pushed onto at `+0x70`.
pub(crate) const SDA_ACTOR_LIST: usize = 0x8042_9DA0;

/// `0x80429D90` (`r13 - 0x58F0`) - SDA word that receives the shared
/// `0x800B2EC0` scale word in [`d_base_pre_draw`].
pub(crate) const SDA_SAVED_RANDOM_SEED: usize = 0x8042_9D90;

/// `0x80429D98` (`r13 - 0x58E8`) - SDA pointer to the `float[3]` copied into
/// `+0xAC..+0xB4` and `+0xB8..+0xC0` by the constructor.
pub(crate) const SDA_CONSTRUCT_POS_PTR: usize = 0x8042_9D98;

/// `0x80429D9C` (`r13 - 0x58E4`) - SDA pointer to the three `int16` values
/// copied into `+0x100..+0x104` and `+0x106..+0x10A`.
pub(crate) const SDA_CONSTRUCT_ANGLE_PTR: usize = 0x8042_9D9C;

/// `0x8042A3B8` (`r13 - 0x52C8`) - module descriptor table published by
/// `game::profile`; entry `<u16 id>` supplies the word stored at `+0x120`.
pub(crate) const SDA_PROFILE_TABLE_PTR: usize = 0x8042_A3B8;

/// `0x8042BC30` (`r2 - 0x7450`) - the constant `0.0f` stored three times at
/// `+0xD0`.
pub(crate) const BASE_ACTOR_ZERO_8042BC30: usize = 0x8042_BC30;

/// `0x8042BC34` (`r2 - 0x744C`) - the constant `1.0f` stored three times at
/// `+0xDC`.
pub(crate) const BASE_ACTOR_ONE_8042BC34: usize = 0x8042_BC34;

/// `0x8042A3A8` (`r13 - 0x52D8`) - first of the two SDA callback words
/// written by [`d_base_init_loader`].
pub(crate) const SDA_LOADER_CALLBACK_A: usize = 0x8042_A3A8;

/// `0x8042A3AC` (`r13 - 0x52D4`) - second of the two SDA callback words
/// written by [`d_base_init_loader`].
pub(crate) const SDA_LOADER_CALLBACK_B: usize = 0x8042_A3AC;

/// `0x8006C670` - the 8-byte stub `li r3,2; blr` (Ghidra `LAB_8006c670`)
/// installed in SDA by [`d_base_init_loader`].
pub(crate) const FN_LOADER_RETURN_TWO: usize = 0x8006_C670;

/// `0x8006C680` - the empty leaf (Ghidra `DAT_8006c680`, but it is a `blr`)
/// installed next to [`FN_LOADER_RETURN_TWO`].
pub(crate) const FN_LOADER_NOTHING: usize = 0x8006_C680;

/// `0x8006C420` - the base-class constructor of this family; installs the
/// `0x8030F1D8` vtable and fills `+0x64..+0x6C`.
pub(crate) const FN_D_BASE_CTOR: usize = 0x8006_C420;

/// `0x8006C490` - base-class teardown helper `(object, mode)`; it unlinks the
/// `0x801618C0`-registered resource, calls `0x80161C40(object, 0)` and, when
/// `mode > 0`, frees the object through `0x80162920`.
pub(crate) const FN_D_BASE_DTOR: usize = 0x8006_C490;

/// `0x8006C540` - the base class's "is active" slot (`vtable + 0xC`): the
/// sign bit of `0x80161D90()`.
pub(crate) const FN_D_BASE_PRE_CREATE: usize = 0x8006_C540;

/// `0x800B2EC0` - `() -> u32`, reads the shared effect/scale word in SDA.
pub(crate) const FN_GET_RANDOM_SEED: usize = 0x800B_2EC0;

/// `0x80160F60` - list unlink: `(head_address, node)`; the exact inverse of
/// [`FN_ADD_LAST_LINE_NODE`].
pub(crate) const FN_REMOVE_LINE_NODE: usize = 0x8016_0F60;

/// `0x801620E0` - `(this) -> u32`, `1` when `+0xB` is zero and bit 1 of `+0xF`
/// is clear (already translated in `crate::resource::registry`).
pub(crate) const FN_F_BASE_PRE_EXECUTE: usize = 0x8016_20E0;

/// `0x801621E0` - `(this) -> u32`, the same shape as
/// [`FN_F_BASE_PRE_EXECUTE`] but testing bit 3 of `+0xF`.
pub(crate) const FN_F_BASE_PRE_DRAW: usize = 0x8016_21E0;

/// `0x80162110` - empty leaf (`blr` only); the tail-branch target of
/// [`d_base_post_execute`], which is base-vtable slot `+0x28`.
pub(crate) const FN_F_BASE_POST_EXECUTE: usize = 0x8016_2110;

/// `0x80162B00` - `(id, owner) -> u32`, register/create a resource object;
/// returns `0` when `owner` is `0`.
pub(crate) const W213F_FN_8016_2B00: usize = 0x8016_2B00;

/// `0x80162B20` - `(this, a, b)`, forwards to `0x80162A70(this, 0, a, b)`.
pub(crate) const W213F_FN_8016_2B20: usize = 0x8016_2B20;

// ===========================================================================
// Wave 214 lane A - the 0x8006C8A0..0x8006CBA0 derived-class predicate batch
// ===========================================================================
//
// Nine bodies from the tail of the `0x8006C420..0x8006CC00` `Base_c` family
// whose derived vtable is `0x8030F228` (installed by `0x8006C6D0`). Five of
// them are vtable slots of that table; four are free helpers, three of which
// publish the family's placement pair before they enter the bank factory
// `0x80162B00`.
//
// ```
// 0x8030F228 +0x10  0x8006C8A0   b 0x8006C570            (-> 0x80161DA0)
//            +0x18  0x8006C8B0   "0x8006C580(this) != 0"
//            +0x24  0x8006C8F0   "layout state is neither 1 nor 5"
//            +0x28  0x8006C980   stage-2 velocity latch, then the
//                                empty 0x80162110 hook
//            +0x30  0x8006C9F0   "+0x124 byte, gated on 0x801621E0"
// ```
//
// The four helpers `0x8006CA70` / `0x8006CA80` / `0x8006CBA0` / `0x8006CAE0`:
// the first publishes the two SDA pointers `0x80429D98` / `0x80429D9C` that
// `d_base_actor_ctor` copied into every instance at construction, the next two use it
// around their factory entry, and the last walks the `0x80377A10` registry for
// every type-`2` node and calls vtable slot `+0x50` on each.
//
// Every size below was re-derived from the prologue and the closing `blr`.
// Eight match `work/ghidra/main-gb/export/functions.tsv` exactly; `0x8006CAE0`
// ends after 84 real bytes and the tsv's 88 is the slot up to the next 16-byte
// boundary at `0x8006CB40`. No size here is a 16/20-byte prologue artefact.
//
// No new function-name constants are needed: the callees `0x8006C500`,
// `0x8006C570`, `0x8006C580`, `0x8006C600`, `0x8006C6B0` are already bodies in
// this module, and `0x801620E0` / `0x801621E0` / `0x80162DB0` / `0x80162A70` /
// `0x80162D50` are already translated in `crate::resource::registry`, while
// `0x80107F10` is reached through the existing `W213A_FN_80107F10_A` +
// `call0_r_A` pair. The SDA sources `0x80429D98` / `0x80429D9C` / `0x80429D90`
// and the `0x800B2EC0` getter are reused from the `W213F_*` block. The single
// new constant is the mode halfword `0x80428732`.

// ---------------------------------------------------------------------------
// Addresses used below
// ---------------------------------------------------------------------------

/// `0x80428732` (`r13 - 0x6F4E`): the `u16` low half of the global mode word
/// that `game::bases` compares against `3` and `9`, read here with `lhz` and
/// used as the registry key handed to [`d_base_search_base_by_prof_name`].
///
/// `// inferred:` the same halfword is tested as "vibration lock" by
/// `game::actor` (`SDA_VIBRATION_LOCK`) and as "game mode" by
/// `game::bases`; this lane only needs the fact that it is a `u16` key for the
/// `0x80377A10` node list, which is what the `lhz` / `0x8006C500` pair does.
pub(crate) const SDA_ACTOR_PARENT_PROFILE: usize = 0x8042_8732;

// ===========================================================================
// Wave 214 lane B - the 0x8006CC00..0x8006CE70 "falling actor" motion leaves
// ===========================================================================
//
// Nine bodies from one main.dol run: the per-frame motion kernel that every
// actor of the `0x8012xxxx` controller family calls (`0x80121B00` calls
// `0x8006CD90`, `0x8006CDE0`, `0x8006CD40` in that order; `0x80121A80` and the
// `0x8011F7xx` handlers call the same trio in other combinations).
//
// Field map read off the nine bodies (no offsets overlap and the three-float
// runs are consistent):
//
// | offset | type | role |
// |---|---|---|
// | `+0x7C` | 12 `f32` | pose matrix written by `0x801C0BD0` |
// | `+0xAC..+0xB4` | `f32` x3 | world position |
// | `+0xE8..+0xF0` | `f32` x3 | velocity (x, vertical, z) |
// | `+0xF4` | `f32` | horizontal-velocity reference used by `0x8006CD90` |
// | `+0xF8` | `f32` | vertical floor of `0x8006CDE0` |
// | `+0x102` | `u16` | second angle of the `+0x100..+0x104` triple |
// | `+0x108` | `s16` | heading, `0x10000` units per turn |
// | `+0x10C` | `f32` | speed (also copied into `+0xE8`) |
// | `+0x110` | `f32` | speed target of `0x8006CE10` |
// | `+0x114` | `f32` | vertical accel/step |
// | `+0x118` | `f32` | vertical reference of `0x8006CE70` and floor of `0x8006CC00` |
// | `+0x11C` | `f32` | ramp step of `0x8006CD90`/`0x8006CE10` |
//
// Every size below was re-derived from the prologue and the closing `blr`. All
// nine match `work/ghidra/main-gb/export/functions.tsv`; four of the nine
// (`0x8006CD90`, `0x8006CDE0`, `0x8006CE10`, `0x8006CE70`) carry four bytes of
// alignment padding after the `blr`, so their instruction extent is four bytes
// shorter than the inventory value (noted per body). None is a 16/20-byte
// prologue artefact.
//
// New constants are suffixed `_B`. Existing module constants are reused:
// `W103_SIN_80237BD0`, `W103_COS_80237C40` and `w103_sin_cos` (the two
// table-driven trig wrappers), `FN_PSMTX_TRANS` (the translation-matrix
// constructor) and `w211a_call_3f_1u` (the `f32, f32, f32, u32` call form).

/// `0x8042BC38` (`r2 - 0x7448`): the `f32` angle unit `0.00390625` (`1/256`).
///
/// observed: the word in `work/dol/main.elf` is `0x3B800000`. It converts the
/// signed 16-bit heading at `+0x108` into the 256-units-per-turn argument of
/// [`W103_SIN_80237BD0`] / [`W103_COS_80237C40`], exactly like the sibling
/// scales at `0x8042B8C0`, `0x8042BAA0` and `0x8042BAD8`.
pub(crate) const F32_FIDX_PER_ANGLE_UNIT: usize = 0x8042_BC38;

/// `0x8016EDD0(matrix, &u16)`: submits the halfword as an angle packet for the
/// matrix handle.
///
/// observed: `0x8006CCB0` passes `this + 0x7C` as the handle and the address of
/// the `+0x102` halfword as the packet id; the callee is the translated
/// `resource::registry::m_mtx_yrot_m`, which ignores a zero id.
pub(crate) const FN_MTX_ROTATE_Y: usize = 0x8016_EDD0;

// ===========================================================================
// Wave 214, lane C - the `0x8006CED0..0x8006D3B0` records
//
// Nine bodies from the `0x8006Cxxx`/`0x8006Dxxx` run that follows the
// `Base_c` family of wave 213 lane F. They are the constructor, destructor and
// helpers of one embedded sub-object of the gameplay actor: the block that the
// actor constructor `0x80064110` builds at `actor + 0x1EC`, i.e. between the
// `0x8008C200` block at `+0x148` and the `0x800D9860` block at `+0x2DC`.
//
// Every size below was re-derived from the prologue and the closing `blr`.
// Eight match `work/ghidra/main-gb/export/functions.tsv` exactly; `0x8006CFE0`
// matches the tsv's 172 only because the tsv folds the second half of the
// initialiser (a separate entry point at `0x8006D000`, reached only by the
// `b` at `0x8006CFC`) into the same slot. New constants are prefixed `W214C_`;
// existing helpers (`platform`, `read_f32`, `write_f32`, `da_py_mng_inc_coin`,
// `da_py_mng_add_score`, `d_audio_get_remote_player`, `d_audio_cvt_snd_objct_pos_8006a4b0`, the `crate::game::stage`
// helpers and `crate::resource::archive::arc_heap_free_object`) are reused
// rather than redeclared.
//
// `r13 = 0x8042F680` and `r2 = 0x80433080` throughout, so `r13 - 0x58B0` =
// `0x80429DD0`, `r13 - 0x5920` = `0x80429D60`, `r2 - 0x7440` = `0x8042BC40`
// (`0.0f`), `r2 - 0x743C` = `0x8042BC44` (`8.0f`) and `r2 - 0x7438` =
// `0x8042BC48` (the `2^52 + 2^31` bias of the signed-int conversion idiom).
// ===========================================================================

// ---------------------------------------------------------------------------
// Addresses and field offsets used below
// ---------------------------------------------------------------------------

/// `0x8030F3D0` (`DAT_8030f3d0`) - the vtable installed at `+0x00` by
/// [`d_bc_construct`]. Its slot `+0x08` is [`d_bc_destruct`] (the delete slot), and
/// the words at `+0x18` are the shared `0x8007AC40` family leaves.
pub(crate) const W214C_VTABLE_8030F3D0: u32 = 0x8030_F3D0;

/// `0x8006D440` - the 20-byte leaf `li r4,-1` / `li r0,0` / `stb r4,0xE1(r3)` /
/// `stb r0,0xE0(r3)` / `blr`; resets the two bytes at `+0xE0`/`+0xE1`.
pub(crate) const W214C_FN_8006_D440: usize = 0x8006_D440;

/// `0x802EF55C` - the `u16` angle `0x09FB` (2555) stored at `+0xBE` by
/// [`d_bc_init`]. The image reads it with `lha` and writes it with `sth`, so
/// only the low halfword survives.
pub(crate) const W214C_ANGLE_802EF55C: usize = 0x802E_F55C;

/// `0x802EF584` - the `u16` angle `0xF605` (`-2555` as `i16`) stored at `+0xC2`
/// by [`d_bc_init`], read/written exactly like
/// [`W214C_ANGLE_802EF55C`].
pub(crate) const W214C_ANGLE_802EF584: usize = 0x802E_F584;

/// `0x8042BC40` (`r2 - 0x7440`) - `0.0f`, stored three times at `+0x20`.
pub(crate) const W214C_F32_ZERO_8042BC40: usize = 0x8042_BC40;

/// `0x8042BC44` (`r2 - 0x743C`) - `8.0f`, the half-cell step of
/// [`d_bc_check_many_point`] and the centre offset of [`d_bc_get_bg_coin`].
pub(crate) const W214C_F32_EIGHT_8042BC44: usize = 0x8042_BC44;

/// `0x80429D60` (`r13 - 0x5920`) - the sound object handed to `0x80198C30`.
pub(crate) const W214C_SDA_SOUND_80429D60: usize = 0x8042_9D60;

/// `0x80429DD0` (`r13 - 0x58B0`) - the scene/tile object handed to
/// `0x80077860` and `0x80078250`.
pub(crate) const W214C_SDA_TILE_80429DD0: usize = 0x8042_9DD0;

// ===========================================================================
// Wave 214, lane D - the tile-step record builders and the animation-node
// reset `0x8006D440..0x8006DFC0`
// ===========================================================================
//
// Nine bodies from one run of `main.dol`; every one of them is a record builder
// for the stage step/contact system or the per-frame animation-node reset:
//
// * `0x8006D440` - clear the two hit bytes of a node;
// * `0x8006D460` - close a step by merging one probe result into the node's
//   per-kind hit mask;
// * `0x8006D6D0` - thin wrapper that adds the node's layer byte and tag;
// * `0x8006D770` - build a 0x14-byte "effect placement" record
//   (`0x80088970`) with a direction derived from the mask bits;
// * `0x8006D8A0` / `0x8006D9B0` - build a 0x10-byte "tile actor" record
//   (`0x800883E0`) for one point, returning a per-mode bit word;
// * `0x8006DB30` - the animation-node reset;
// * `0x8006DD50` / `0x8006DE10` - the two swept record builders used by that
//   reset, which walk a segment through `0x8006DFC0` / `0x8006E490`.
//
// `functions.tsv` reports 20 / 616 / 152 / 300 / 272 / 372 / 536 / 188 / 432
// bytes. Every value was re-checked against the prologue and the closing
// `blr`: the last instruction of each body is a `bclr 20,0` that ends exactly
// four bytes before the next table entry (`0x8006D454`, `0x8006D6C8`,
// `0x8006D768`, `0x8006D89C`, `0x8006D9B0`, `0x8006DB24`, `0x8006DD48`,
// `0x8006DE0C`, `0x8006DFC0`), so **none** of the nine sizes is a prologue
// artefact. The `bl 0x802DCD74` / `bl 0x802DCDC0` pairs in `0x8006D460`,
// `0x8006D770`, `0x8006D8A0` and `0x8006D9B0` are the outlined
// `__savegprlr_25..31` / `__restgprlr_25..31` family described in the module
// header, not logic calls; they are omitted below.
//
// The stage half of this code is already translated on the caller side: see
// [`crate::game::stage::d_bc_check_wall_0130`] (`0x80070130`), which calls three of
// these bodies as `W103_STEP_A`/`B`/`C` with `(x: f64, y: f64, actor, flags,
// mode)`, and [`crate::game::stage::fn_80088970`] /
// [`crate::game::stage::tile_actor_spawn_move_or_replace`], the two record consumers. The record
// layouts below are taken from those two translations plus the raw stores.
//
// Two float notes that matter for faithfulness:
//
// * the coordinates are *double-precision* in `f1`/`f2`. `0x80070BA0` starts
//   with `fctiwz f1,f1` and `0x8006E490` with `lwz r5,0x14(r3)` /
//   `fadds f31,f3,f1`, i.e. both read their operands as `f64`, so a
//   single-precision value produced by `fdivs` still has to be widened with
//   `f32 as f64` before it is handed over (the value itself is unchanged).
// * `0x8006D460` and `0x8006DE10` mix both widths on purpose: `fctiwz`,
//   `fneg` and `fabs` are double forms, `fsubs`/`fadds`/`fdivs`/`frsp` are
//   single forms. Each conversion is called out at its use.

// ---------------------------------------------------------------------------
// Callees outside this lane (called by absolute address; not translated here)
// ---------------------------------------------------------------------------

/// `0x80070BA0` - 16-bit cell mask probe `(x: f64, y: f64, layer) -> u32`.
///
/// `// observed:` `fneg f0,f2` / `fctiwz f1,f1` / `fctiwz f0,f0`, then
/// `0x80070C40((int)x & 0xFFFF, (int)-y & 0xFFFF, layer)`. Translated as
/// [`crate::game::stage::d_bc_get_unit_type`]; only its first word is used here.
pub(crate) const W214D_PROBE_MASK_80070BA0: usize = 0x8007_0BA0;

/// `0x80070BF0` - cell kind probe, same arguments and same quantisation.
///
/// `// observed:` byte-identical to `0x80070BA0` up to the `0x80070C40` call;
/// translated as [`crate::game::stage::d_bc_get_unit_kind`].
pub(crate) const W214D_PROBE_KIND_80070BF0: usize = 0x8007_0BF0;

/// `0x80070530` - `(height: f64, actor) -> i32` tag selector.
///
/// `// observed:` returns `[actor+0x98]` unless `[actor+0x99] != -1`, the
/// player query `0x8005F900` succeeds, and `height > [player+0xB0]`. Translated
/// as [`crate::game::stage::d_bc_get_plr_no`].
pub(crate) const W214D_TAG_80070530: usize = 0x8007_0530;

/// `0x80070C80` - `[this+4] -> +0x38C` byte, `0` when `[this+4]` is null.
///
/// Translated as [`crate::game::stage::d_bc_get_actor_kind`].
pub(crate) const W214D_LINKED_BYTE_80070C80: usize = 0x8007_0C80;

/// `0x802E8614` - `b 0x802E4E5C`, the double-precision `fmod`.
///
/// `// observed:` one instruction (`b 0x802e4e5c`), so the argument registers
/// are unchanged; [`crate::engine::main_loop::ieee754_fmod`] documents the body
/// as a truncated `fmod`.
pub(crate) const W214D_FMOD_THUNK_802E8614: usize = 0x802E_8614;

/// `0x80088970` - stage actor record -> effect placement.
///
/// Translated as [`crate::game::stage::fn_80088970`] (`stage_actor_place_effect`);
/// it reads `+0x00` x, `+0x04` y, `+0x08` shape index, `+0x0C` selector,
/// `+0x10` class byte and the two flag bytes `+0x11`/`+0x12`.
pub(crate) const W214D_PLACE_EFFECT_80088970: usize = 0x8008_8970;

/// `0x800883E0` - stage actor record -> tile actor spawn/move, returns `0`/`1`.
///
/// Translated as [`crate::game::stage::tile_actor_spawn_move_or_replace`], but that body is typed
/// `void`; the original leaves the boolean in `r3` before its
/// `0x802DCD94` restore, so the call sites below use the address to keep the
/// result.
pub(crate) const W214D_SPAWN_TILE_800883E0: usize = 0x8008_83E0;

/// `0x8006E720` - `(node, movement word) -> u32` animation-state update.
///
/// `// observed:` 640-byte body; it loads `[node+0x14]` and returns the word
/// the callers keep in `r31` (`0x8006DB30` masks `0x6000`, `0x10000` and
/// `0x3FFE000` out of it). Not translated here.
pub(crate) const W214D_NODE_FLAGS_8006E720: usize = 0x8006_E720;

/// `0x8006DFC0` - first swept-record walker `(node, mode, x: f64, y: f64) ->
/// u32`, 1232 bytes.
///
/// `// observed:` `lwz r5,0x14(r3)` / `fmr f29,f2` prologue, `bl 0x80070BA0`
/// and `bl 0x80070BF0` in the body, `0x80`-style bit masks in the result.
pub(crate) const W214D_WALK_A_8006DFC0: usize = 0x8006_DFC0;

/// `0x8006E490` - second swept-record walker, same four arguments.
///
/// `// observed:` `lwz r5,0x14(r3)` / `lfs f3,0x0(r5)` /
/// `fadds f31,f3,f1` / `fadds f30,f0,f2`: the two coordinates are added to the
/// node position before the probes run.
pub(crate) const W214D_WALK_B_8006E490: usize = 0x8006_E490;

/// `0x8006D120` - `(target: f64, cursor: *mut f32) -> u32` segment stepping.
///
/// `// observed:` `if (target <= *cursor) return 1;` otherwise
/// `*cursor += 0.125f` (clamped to `target`) and `return 0`.
pub(crate) const W214D_CURSOR_STEP_8006D120: usize = 0x8006_D120;

/// `0x8015F470` - `b 0x8015F480`, "move an `f32` toward a target".
///
/// Already modelled by the module's `call_move_f32`; that helper is reused
/// below instead of adding a second wrapper.
pub(crate) const W214D_MOVE_F32_8015F470: usize = 0x8015_F470;

// ---------------------------------------------------------------------------
// Data outside this lane
// ---------------------------------------------------------------------------

/// `0x802EF5E0` - four `u32` hit-table words indexed by the step index.
///
/// `// observed:` `819 819 8899 4899`; `0x8006D460` ORs `0x80` into the node's
/// `+0xE0` byte when a word intersects the probe mask. The caller
/// `0x80070130` tests the same `0x819`/`0x8899`/`0x4899` values.
pub(crate) const W214D_HIT_TABLE_802EF5E0: usize = 0x802E_F5E0;

/// `0x802EF5F0` / `0x802EF600` - two per-mode `u32` result words, indexed with
/// `mode & 3`.
///
/// `// observed:` `0x200 0x200 0x80000000 0x800000` and
/// `0x100 0x100 0x40000000 0x400000`.
pub(crate) const W214D_HIT_TABLE_802EF5F0: usize = 0x802E_F5F0;
pub(crate) const W214D_HIT_TABLE_802EF600: usize = 0x802E_F600;

/// `0x802EF55C` - the `i16` copied into `node+0xBE` by the reset.
///
/// `// observed:` read with `lha r3,0x14(r3)` from `0x802EF548`; the halfword
/// at `0x802EF55C` is `0`.
pub(crate) const W214D_NODE_CONST_802EF55C: usize = 0x802E_F55C;

/// `0x8030F288` - six 12-byte member descriptors, one per node mode.
///
/// `// observed:` `{ +0x00 offset, +0x04 index, +0x08 slot }` =
/// `{0, -1, 0x8006EE90}` x3, `{0, -1, 0x8006EEA0}`, `{0, -1, 0x8006EEE0}`,
/// `{0, -1, 0x8006EF10}`; every index is `-1`, so the descriptor names a
/// direct function pointer. The table base is also passed in `r4` to the
/// resolved function.
pub(crate) const W214D_NODE_MODE_TABLE_8030F288: usize = 0x8030_F288;

/// `0x80355F08` - the 12-byte member descriptor used by the other dispatch of
/// [`d_bc_check_foot`].
///
/// `// unknown:` it sits in BSS, so the three words are filled in by the node
/// constructor at run time and cannot be read from the shipped image; only the
/// descriptor address is literal.
pub(crate) const W214D_NODE_DESC_80355F08: usize = 0x8035_5F08;

/// `0x80429E18` (`r13 - 0x5868`) - the stage contact/effect manager word that
/// both record consumers receive in `r3`.
///
/// `// inferred:` the module's [`crate::ui::hud`] and [`crate::game::enemies`]
/// rows name the same slot "collision manager"/"effect system".
pub(crate) const W214D_CONTACT_80429E18: usize = 0x8042_9E18;

/// `0x80429DAA` / `0x80429DA8` (`r13 - 0x58D6` / `r13 - 0x58D8`) - the two
/// `u16` probe latches the swept builders reset to `0xFFFF`.
pub(crate) const W214D_LATCH_80429DAA: usize = 0x8042_9DAA;
pub(crate) const W214D_LATCH_80429DA8: usize = 0x8042_9DA8;

/// `f32` constants read through `r2` (`0x8043_3080`), values re-read from
/// `work/dol/main.elf`.
///
/// | address | offset | value |
/// |---|---|---|
/// | `0x8042BC40` | `-0x7440` | `0.0` |
/// | `0x8042BC44` | `-0x743C` | `8.0` |
/// | `0x8042BC58` | `-0x7428` | `16.0` |
/// | `0x8042BC5C` | `-0x7424` | `0.25` |
/// | `0x8042BC60` | `-0x7420` | `2.0` |
/// | `0x8042BC64` | `-0x741C` | `0.125` |
/// | `0x8042BC68` | `-0x7418` | `1.0` |
/// | `0x8042BC6C` | `-0x7414` | `0.03` |
/// | `0x8042BC70` | `-0x7410` | `0.01` |
/// | `0x8042BC74` | `-0x740C` | `4096.0` |
pub(crate) const W214D_F_ZERO_8042BC40: usize = 0x8042_BC40;
pub(crate) const W214D_F_EIGHT_8042BC44: usize = 0x8042_BC44;
pub(crate) const W214D_F_SIXTEEN_8042BC58: usize = 0x8042_BC58;
pub(crate) const W214D_F_QUARTER_8042BC5C: usize = 0x8042_BC5C;
pub(crate) const W214D_F_TWO_8042BC60: usize = 0x8042_BC60;
pub(crate) const W214D_F_EIGHTH_8042BC64: usize = 0x8042_BC64;
pub(crate) const W214D_F_ONE_8042BC68: usize = 0x8042_BC68;
pub(crate) const W214D_F_THIRTY_8042BC6C: usize = 0x8042_BC6C;
pub(crate) const W214D_F_HUNDREDTH_8042BC70: usize = 0x8042_BC70;
pub(crate) const W214D_F_4096_8042BC74: usize = 0x8042_BC74;

/// `0x8042BC48` (`-0x7438`) - the `0x4330000080000000` double.
///
/// `// observed:` the classic "unsigned 32-bit to double" magic; the bodies
/// only subtract it, so the value is documented here instead of being
/// reproduced.
pub(crate) const W214D_D_MAGIC_8042BC48: usize = 0x8042_BC48;

/// `0x8042BC50` (`-0x7430`) - the double `16.0`, the modulus of
/// [`d_bc_set_bg_damage_flag`]'s `fmod`.
pub(crate) const W214D_D_SIXTEEN_8042BC50: usize = 0x8042_BC50;

// ---------------------------------------------------------------------------
// Lane-local helpers (the module's existing ones do not cover these shapes)
// ---------------------------------------------------------------------------

/// Reads one big-endian `f64` from the image.
///
/// # Safety
/// `addr` must be readable for eight bytes.
#[inline]
pub(crate) unsafe fn read_f64_D(addr: usize) -> f64 {
    let high = platform::read_u32(addr) as u64;
    let low = ActUnkReadF64DAddrView::at(addr).unk_4() as u64;
    f64::from_bits((high << 32) | low)
}

/// `(f64, f64, u32) -> u32` - the two cell probes.
///
/// # Safety
/// `addr` must be `0x80070BA0`- or `0x80070BF0`-shaped and the layer live.
#[inline]
pub(crate) unsafe fn w214d_probe_D(addr: usize, x: f64, y: f64, layer: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f64, f64, u32) -> u32);
    function(x, y, layer)
}

/// `(f64, f64) -> f64` - the `fmod` thunk.
///
/// # Safety
/// `addr` must be `0x802E8614` (a plain branch to the `fmod` body).
#[inline]
pub(crate) unsafe fn w214d_fmod_D(addr: usize, x: f64, y: f64) -> f64 {
    let function = crate::platform::guest_fn!(addr, fn(f64, f64) -> f64);
    function(x, y)
}

/// `(f64, u32) -> i32` - the tag selector `0x80070530`.
///
/// # Safety
/// `addr` must be that entry point and `actor` live at `+0x98..+0x9A`.
#[inline]
pub(crate) unsafe fn w214d_tag_D(addr: usize, height: f64, actor: u32) -> i32 {
    let function = crate::platform::guest_fn!(addr, fn(f64, u32) -> i32);
    function(height, actor)
}

/// `(u32) -> u8` - the linked-record byte `0x80070C80`.
///
/// # Safety
/// `addr` must be that entry point and `this+4` a valid word.
#[inline]
pub(crate) unsafe fn w214d_linked_byte_D(addr: usize, this: u32) -> u8 {
    let function = crate::platform::guest_fn!(addr, fn(u32) -> u8);
    function(this)
}

/// `(u32, u32, f64, f64) -> u32` - the two swept walkers.
///
/// # Safety
/// `addr` must be `0x8006DFC0`- or `0x8006E490`-shaped and `node+0x14` live.
#[inline]
pub(crate) unsafe fn w214d_walk_D(addr: usize, node: u32, mode: u32, x: f64, y: f64) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(u32, u32, f64, f64) -> u32);
    function(node, mode, x, y)
}

/// `(f64, *mut f32) -> u32` - the segment cursor step `0x8006D120`.
///
/// # Safety
/// `addr` must be that entry point and `cursor` writable.
#[inline]
pub(crate) unsafe fn w214d_cursor_step_D(addr: usize, target: f64, cursor: &mut f32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f64, *mut f32) -> u32);
    // The callee steps the cursor through its address: a guest copy.
    let slot = crate::platform::GuestLocal::new(*cursor);
    let result = function(target, slot.as_mut_ptr());
    *cursor = *slot;
    result
}

/// `(u32, u32) -> u32` - the animation-state update `0x8006E720`.
///
/// # Safety
/// `addr` must be that entry point and `node+0x14` live.
#[inline]
pub(crate) unsafe fn w214d_node_flags_D(addr: usize, node: u32, movement: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(u32, u32) -> u32);
    function(node, movement)
}

/// Resolves the target of the pointer-to-member helper `0x802DCBFC` and
/// returns `(adjusted this, target)`.
///
/// The helper's raw body is `lwz r0,0(r12)` / `lwz r11,4(r12)` /
/// `lwz r12,8(r12)` / `add r3,r3,r0` / (`blt` past) /
/// `lwzx r12,r3,r12` / `lwzx r12,r12,r11` / `mtctr r12` / `bctr`, so:
///
/// * `descriptor+0x00` is added to `r3`;
/// * when `descriptor+0x04 < 0` the word at `+0x08` *is* the function pointer;
/// * otherwise `descriptor+0x08` is the offset of the vtable word inside the
///   adjusted object and `descriptor+0x04` is the byte offset of the slot.
///
/// `// observed:` this reproduces the module's dispatcher note: `r12` cannot be
/// set through `crate::platform`, so the resolution is spelled out here and the
/// two dispatch sites of [`d_bc_check_foot`] stay faithful.
///
/// # Safety
/// `descriptor` must be a readable 12-byte record and the resolved pointer a
/// valid entry point.
#[inline]
pub(crate) unsafe fn w214d_member_target_D(descriptor: usize, object: u32) -> (u32, usize) {
    let offset = ActUnkW214dMemberTargetDDescriptor::at(descriptor).unk_0();
    let index = ActUnkW214dMemberTargetDDescriptor::at(descriptor).unk_4();
    let slot = ActUnkW214dMemberTargetDDescriptor::at(descriptor).unk_8();
    let adjusted = object.wrapping_add(offset);
    let target = if index < 0 {
        slot as usize
    } else {
        let table = platform::read_u32(adjusted as usize + slot as usize) as usize;
        platform::read_u32(table + index as usize) as usize
    };
    (adjusted, target)
}

/// Calls a resolved member with two integer arguments.
///
/// # Safety
/// `target` must be a live entry point taking `(r3, r4)`.
#[inline]
pub(crate) unsafe fn w214d_member_call_D(descriptor: usize, object: u32, arg: u32) -> u32 {
    let (adjusted, target) = w214d_member_target_D(descriptor, object);
    let function = crate::platform::guest_fn!(target, fn(u32, u32) -> u32);
    function(adjusted, arg)
}

/// Calls a resolved member with two integer arguments and one `f64`.
///
/// # Safety
/// `target` must be a live entry point taking `(r3, r4, f1)`.
#[inline]
pub(crate) unsafe fn w214d_member_call_f64_D(
    descriptor: usize,
    object: u32,
    arg: u32,
    value: f64,
) -> u32 {
    let (adjusted, target) = w214d_member_target_D(descriptor, object);
    let function = crate::platform::guest_fn!(target, fn(u32, u32, f64) -> u32);
    function(adjusted, arg, value)
}

// ===========================================================================
// Wave 214, lane E - the `0x8006DFC0..0x8006F600` ground-contact run
//
// Nine bodies of the gameplay actor's per-frame terrain contact resolver: the
// two big "move by (dx, dy) and settle the actor against the tile grid"
// drivers, the small grid-probe classifier, the fall/landing predicate, the
// sloped-ground entry that branches on the low bit of a grid record, the two
// slope sweeps (single column and scanned column), and the single-point
// contact test they are built on.
//
// ## Actor layout used here
//
// | offset | meaning |
// |---|---|
// | `+0x08` | contact/grid record: word 0 flag, words 2/3 the offsets |
// | `+0x0C` | current grid record pointer (tested for null) |
// | `+0x14` | world position vector, `f32 x`, `f32 y` |
// | `+0x18` | secondary position vector (probe origin) |
// | `+0x1C` | surface normal / velocity vector (x, y) |
// | `+0x30` | vertical speed used to clamp the landing snap |
// | `+0x88` | 32-bit state flag word |
// | `+0x90`/`+0x94` | latched first-contact words (written once) |
// | `+0x9A`/`+0x9C` | 16-bit contact x/y of the last accepted move |
// | `+0xA4` | pose/state index (`7` clears the vertical component) |
// | `+0xAC`/`+0xAD` | animation id and its previous value |
// | `+0xBC` | byte flag word (`|= 4` on a state change) |
// | `+0xBD`/`+0xBE` | contact id byte and `i16` state id |
// | `+0xE0` | byte flag word |
// | `+0xE2`/`+0xE3` | "contact established" byte and its direction byte |
// | `+0xE4` | "moved this frame" byte |
// | `+0xEC` | terrain/layer id handed to every tile query |
//
// ## Terrain queries (all `(f32 x, f32 y, u32 layer) -> u32`)
//
// * `0x80070BA0` - mask of the tile class at the point (`0x8899` is the
//   "solid" bit set; `0x20` marks a slope).
// * `0x80070BF0` - second word of the same tile: low byte the surface class
//   (`8`, `10`, `12` are the slope/friction classes) and byte 2 the tile kind.
// * `0x80070C40` / `0x80070C60` - the same pair of queries on the whole-tile
//   grid (arguments already truncated to the tile).
// * `0x800704D0` - "point is inside the loaded tile window" predicate.
// * `0x80070A40` - "point is on a climbable surface" classifier: `0` and `2`
//   are the two accepted results.
//
// ## Result bits returned to the caller
//
// `0x80000000` bit set / `0x40000000` pushed against a wall / `0x3C000000`
// slope contact / `0x00200000` "landed on a slope" / `0x00100000`-class and
// `0x08000000`/`0x04000000` climb flags / `0x00400000`+`0x00002000` the two
// "blocked while stepping" words / `0x00002000` plain contact.
// ===========================================================================

// ---------------------------------------------------------------------------
// Callees used by this run (all lane-suffixed).
// ---------------------------------------------------------------------------

/// `0x800704D0(x, y) -> bool`: the point is inside the loaded tile window.
pub(crate) const FN_800704D0_E: usize = 0x8007_04D0;
/// `0x80070BA0(x, y, layer) -> u32`: solid/slope bit mask of the tile.
pub(crate) const FN_80070BA0_E: usize = 0x8007_0BA0;
/// `0x80070BF0(x, y, layer) -> u32`: class byte + kind byte of the tile.
pub(crate) const FN_80070BF0_E: usize = 0x8007_0BF0;
/// `0x80070A40(x, y, layer) -> u32`: climbable-surface classifier.
pub(crate) const FN_80070A40_E: usize = 0x8007_0A40;
/// `0x80070C40(x, y, layer) -> u32`: tile mask on the truncated tile grid.
/// Both coordinates are already whole-tile integers (`r3`/`r4`).
pub(crate) const FN_80070C40_E: usize = 0x8007_0C40;
/// `0x80070C60(x, y, layer) -> u32`: tile classes on the truncated tile grid.
pub(crate) const FN_80070C60_E: usize = 0x8007_0C60;

/// `0x8006D120(limit, f32 *cursor) -> bool`: step the cursor by `8.0` towards
/// `limit`, clamping it on the last step; returns `1` once it reached it.
pub(crate) const FN_8006D120_E: usize = 0x8006_D120;
/// `0x8006D160(contact) -> u32`: first-contact test.
pub(crate) const FN_8006D160_E: usize = 0x8006_D160;
/// `0x8006D170(this, a, b, flags, f32 *point, mode)`: first-contact handler.
pub(crate) const FN_8006D170_E: usize = 0x8006_D170;
/// `0x8006D3B0(this, a, b, flags, f32 *point) -> u32`: second contact test.
pub(crate) const FN_8006D3B0_E: usize = 0x8006_D3B0;
/// `0x8006D460(x, y, this, mode)`: contact bookkeeping.
pub(crate) const FN_8006D460_E: usize = 0x8006_D460;
/// `0x8006D6D0(x, y, this, flags, mode) -> u32`: step-over test.
pub(crate) const FN_8006D6D0_E: usize = 0x8006_D6D0;
/// `0x8006D8A0(x, y, this, flags, mode) -> u32`: wall test (`0x800000`).
pub(crate) const FN_8006D8A0_E: usize = 0x8006_D8A0;
/// `0x8006D9B0(x, y, this, flags, mode) -> u32`: wall-contact bits.
pub(crate) const FN_8006D9B0_E: usize = 0x8006_D9B0;

/// `0x8006F600(x, y, this, mode) -> u32`: slope contact on the same point.
pub(crate) const FN_8006F600_E: usize = 0x8006_F600;
/// `0x8006F750(y, this, bits, mode)`: commit the contact result.
pub(crate) const FN_8006F750_E: usize = 0x8006_F750;
/// `0x8006F7E0(this, selector) -> u32`: resolve the grid record selector.
pub(crate) const FN_8006F7E0_E: usize = 0x8006_F7E0;

/// `0x80070630(this, contact) -> bool`: "contact accepts a vertical snap".
pub(crate) const FN_80070630_E: usize = 0x8007_0630;
/// `0x80070650(this, contact)`: commit the contact word.
pub(crate) const FN_80070650_E: usize = 0x8007_0650;
/// `0x800706A0(this, contact)`: bind the contact to the moved state.
pub(crate) const FN_800706A0_E: usize = 0x8007_06A0;
/// `0x800707E0(this) -> u32`: current movement-state id.
pub(crate) const FN_800707E0_E: usize = 0x8007_07E0;
/// `0x80070820(this, bool) -> u8`: select the next state byte.
pub(crate) const FN_80070820_E: usize = 0x8007_0820;
/// `0x80070870(this, bool, index) -> u32`: direction/slope acceptance test.
pub(crate) const FN_80070870_E: usize = 0x8007_0870;

/// `0x80088CF0(handle, f32 *xy)`: spawn the two-word position effect.
pub(crate) const FN_80088CF0_E: usize = 0x8008_8CF0;
/// `0x802E8614(x, y) -> f64`: double-precision `fmod` (`b 0x802E4E5C`, the
/// libm remainder routine).
pub(crate) const FN_FMOD_802E8614_E: usize = 0x802E_8614;

/// `0x802EF3F0`: `f32` pairs, stride `8`, indexed by the tile class byte:
/// `[16,-1] [0,1] [16,-0.5] [8,-0.5] [0,0.5] [8,0.5] [16,-2] [32,-2] ...`
/// (height offset, slope gain).
pub(crate) const TABLE_802EF3F0_E: usize = 0x802E_F3F0;
/// `0x802EF520`: class-indexed "surface kind" bytes, `4` marks a wall class.
pub(crate) const TABLE_802EF520_E: usize = 0x802E_F520;
/// `0x802EF534`: class-indexed expected surface direction bytes (`0`/`1`).
pub(crate) const TABLE_802EF534_E: usize = 0x802E_F534;
/// `0x802EF548`: class-indexed `i16` state ids (`0x2000`, `0xE000`, ...).
pub(crate) const TABLE_802EF548_E: usize = 0x802E_F548;
/// `0x802EF55C`: the `i16` state id written on every accepted landing.
pub(crate) const TABLE_802EF55C_E: usize = 0x802E_F55C;
/// `0x802EF584`: the `i16` state id written on the sloped-ground entry.
pub(crate) const TABLE_802EF584_E: usize = 0x802E_F584;

/// `0x80429DA8`/`0x80429DAA` (`r13 - 0x58D8`/`- 0x58D6`): the two `u16`
/// contact counters reset to `0xFFFF` whenever a move is resolved.
pub(crate) const DAT_80429DA8_E: usize = 0x8042_9DA8;
/// `0x80429E18` (`r13 - 0x5868`): the effect handle handed to `0x80088CF0`.
pub(crate) const DAT_80429E18_E: usize = 0x8042_9E18;

/// `0x8042BC40` (`r2 - 0x7440`): `0.0f`.
pub(crate) const F32_ZERO_8042BC40_E: usize = 0x8042_BC40;
/// `0x8042BC44` (`r2 - 0x743C`): `8.0f`.
pub(crate) const F32_EIGHT_8042BC44_E: usize = 0x8042_BC44;
/// `0x8042BC48` (`r2 - 0x7438`): the `f64` `2^52`, the int-to-double bias.
pub(crate) const F64_TWO_POW_52_8042BC48_E: usize = 0x8042_BC48;
/// `0x8042BC50` (`r2 - 0x7430`): the `f64` `2.75` handed to `fmod`.
pub(crate) const F64_PERIOD_8042BC50_E: usize = 0x8042_BC50;
/// `0x8042BC58` (`r2 - 0x7428`): `16.0f`, one tile plus the snap margin.
pub(crate) const F32_SIXTEEN_8042BC58_E: usize = 0x8042_BC58;
/// `0x8042BC60` (`r2 - 0x7420`): `2.0f`.
pub(crate) const F32_TWO_8042BC60_E: usize = 0x8042_BC60;
/// `0x8042BC68` (`r2 - 0x7418`): `1.0f`.
pub(crate) const F32_ONE_8042BC68_E: usize = 0x8042_BC68;
/// `0x8042BC74` (`r2 - 0x740C`): `4096.0f`, the fixed-point scale of the
/// offsets stored in the grid record.
pub(crate) const F32_SCALE_4096_8042BC74_E: usize = 0x8042_BC74;
/// `0x8042BC78` (`r2 - 0x7408`): `0.1f`.
pub(crate) const F32_TENTH_8042BC78_E: usize = 0x8042_BC78;
/// `0x8042BC88` (`r2 - 0x73F8`): `-2.0f`.
pub(crate) const F32_NEG_TWO_8042BC88_E: usize = 0x8042_BC88;
/// `0x8042BC8C` (`r2 - 0x73F4`): `0.5f`.
pub(crate) const F32_HALF_8042BC8C_E: usize = 0x8042_BC8C;
/// `0x8042BC90` (`r2 - 0x73F0`): `4.0f`.
pub(crate) const F32_FOUR_8042BC90_E: usize = 0x8042_BC90;
/// `0x8042BC94` (`r2 - 0x73EC`): `-4.0f`.
pub(crate) const F32_NEG_FOUR_8042BC94_E: usize = 0x8042_BC94;
/// `0x8042BC98` (`r2 - 0x73E8`): `0.6f`.
pub(crate) const F32_SIX_TENTHS_8042BC98_E: usize = 0x8042_BC98;
/// `0x8042BC9C` (`r2 - 0x73E4`): `1.5f`.
pub(crate) const F32_ONE_AND_HALF_8042BC9C_E: usize = 0x8042_BC9C;

// ---------------------------------------------------------------------------
// Call helpers. The original passes floats in `f1..f13` and integers in
// `r3..r10` independently, so the declared order below is "floats first, then
// the integer arguments in register order", the same convention the Ghidra
// export uses for these callees.
// ---------------------------------------------------------------------------

/// Calls `(f32 limit, u32 cursor) -> u32`.
#[inline]
pub(crate) unsafe fn call_1f1_E(addr: usize, f1: f32, r3: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, u32) -> u32);
    function(f1, r3)
}

/// Calls `(f32, u32, u32, u32) -> u32`.
#[inline]
pub(crate) unsafe fn call_1f3_E(addr: usize, f1: f32, r3: u32, r4: u32, r5: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, u32, u32, u32) -> u32);
    function(f1, r3, r4, r5)
}

/// Calls `(f32, f32) -> u32`.
#[inline]
pub(crate) unsafe fn call_2f0_E(addr: usize, f1: f32, f2: f32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32) -> u32);
    function(f1, f2)
}

/// Calls `(f32, f32, u32) -> u32`.
#[inline]
pub(crate) unsafe fn call_2f1_E(addr: usize, f1: f32, f2: f32, r3: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, u32) -> u32);
    function(f1, f2, r3)
}

/// Calls `(f32, f32, u32, u32) -> u32`.
#[inline]
pub(crate) unsafe fn call_2f2_E(addr: usize, f1: f32, f2: f32, r3: u32, r4: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, u32, u32) -> u32);
    function(f1, f2, r3, r4)
}

/// Calls `(f32, f32, u32, u32, u32) -> u32`.
#[inline]
pub(crate) unsafe fn call_2f3_E(addr: usize, f1: f32, f2: f32, r3: u32, r4: u32, r5: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, u32, u32, u32) -> u32);
    function(f1, f2, r3, r4, r5)
}

/// Calls `(f64, f64) -> f64`.
#[inline]
pub(crate) unsafe fn call_f64_f64_E(addr: usize, f1: f64, f2: f64) -> f64 {
    let function = crate::platform::guest_fn!(addr, fn(f64, f64) -> f64);
    function(f1, f2)
}

/// Reads the big-endian `f64` stored at `addr`.
#[inline]
pub(crate) unsafe fn read_f64_E(addr: usize) -> f64 {
    let high = platform::read_u32(addr) as u64;
    let low = ActUnkReadF64EAddrView::at(addr).unk_4() as u64;
    f64::from_bits((high << 32) | low)
}

/// `fmod(value, 2.75)` through `0x802E8614`, evaluated in double precision and
/// rounded back to `f32` (`frsp`) the way every call site does.
#[inline]
pub(crate) unsafe fn fmod_period_E(value: f32) -> f32 {
    call_f64_f64_E(
        FN_FMOD_802E8614_E,
        value as f64,
        read_f64_E(F64_PERIOD_8042BC50_E),
    ) as f32
}

// ===========================================================================
// Wave 214, lane F - the eight `0x8006F600..0x8006FEA0` cell-step helpers
//
// This run sits between lane C's `0x8006CED0..0x8006D4B0` sub-object family and
// the `0x80070130` cell walk that `src/game/stage.rs` (wave 103) already
// translated. The eight bodies form one small subsystem: a per-cell
// "changed?" latch (`0x800704D0`), the two cell probes (`0x80070BA0` /
// `0x80070BF0`), the eight-step and sixteen-step position smoothers, and the
// rejection scan that `0x80070130` runs before its own walk.
//
// | address | Rust function | size | role |
// |---|---|---|---|
// | `0x8006F600` | [`d_bc_check_head_block`] | 324 B | re-probe a moved point and run the two step tests |
// | `0x8006F750` | [`d_bc_check_head_rev`] | 132 B | snap the stored height down to a 1/8 or 1/16 cell edge |
// | `0x8006F7E0` | [`d_bc_check_head_saka`] | 604 B | align the point to the cell grid and latch the surface kind |
// | `0x8006FA40` | [`d_bc_check_wall`] | 84 B | pick the direction from a height's sign, then defer to `0x8006FAA0` |
// | `0x8006FAA0` | [`d_bc_check_wall_common`] | 336 B | apply one direction's state word and accumulate its flags |
// | `0x8006FBF0` | [`d_bc_check_wall_one`] | 244 B | one-shot probe at a single cell offset |
// | `0x8006FCF0` | [`d_bc_check_wall_many`] | 424 B | march the offset across a cell and accumulate the results |
// | `0x8006FEA0` | [`d_bc_check_cancel_wall`] | 648 B | scan from the actor toward the point in 16-unit steps |
//
// Sizes. `work/ghidra/main-gb/export/functions.tsv` reports 324 / 132 / 604 /
// 84 / 336 / 244 / 424 / 648 bytes. Each was re-derived from the prologue and
// the closing instruction, and all eight extents are exact:
//
// * `0x8006F600`: `stwu r1,-0x40` at entry, `blr` at `0x8006F740` (324).
// * `0x8006F750`: `stwu r1,-0x20` at `0x8006F754`, `blr` at `0x8006F7D0` (132).
// * `0x8006F7E0`: `stwu r1,-0x70` at entry, `blr` at `0x8006FA38` (604).
// * `0x8006FA40`: body starts at entry, and the function ends with the tail
//   branch `b 0x8006FAA0` at `0x8006FA90` (84). The `blr` at `0x8006FA94` is
//   dead alignment padding, not part of the extent.
// * `0x8006FAA0`: `blr` at `0x8006FBEC` (336).
// * `0x8006FBF0`: `blr` at `0x8006FCE0` (244).
// * `0x8006FCF0`: `blr` at `0x8006FE94` (424).
// * `0x8006FEA0`: `blr` at `0x80070124` (648).
//
// So there is no prologue or alignment artefact in this run.
//
// Register bases. `r2 = 0x80433080` and `r13 = 0x8042F680`, the values
// `0x8000423C`/`0x80004244` load at start-up, so the small-data floats used
// below resolve to
// `r2 - 0x7440` = `0x8042BC40` (`0.0f`),
// `r2 - 0x7438` = `0x8042BC48` (the `2^52 + 2^31` double bias),
// `r2 - 0x7430` = `0x8042BC50` (`19.0`),
// `r2 - 0x7428` = `0x8042BC58` (`16.0f`),
// `r2 - 0x7418` = `0x8042BC68` (`1.0f`),
// `r2 - 0x740C` = `0x8042BC74` (`4096.0f`, one cell),
// `r2 - 0x7408` = `0x8042BC78` (`0.1f`),
// `r2 - 0x73D4` = `0x8042BCAC` (`0.0625f`) and
// `r2 - 0x73D0` = `0x8042BCB0` (the byte table `01 02 00 00`).
// Every value was re-read from `work/dol/main.elf`; lane C's header documents
// the same `r2` base for this address band.
//
// `0x802DCD74` / `0x802DCDC0` are the outlined `__savegprlr` / `__restgprlr`
// stubs this module already documents (for example at `0x80066120`); the two
// call sites in `0x8006FCF0` and `0x8006FEA0` are register plumbing and are not
// emitted. Their presence also explains why Ghidra types the two bodies as
// `void`: the trailing `__restgprlr` call swallowed the `r3` result that the
// callers actually read.
//
// `no_std`; every call is an original callee reached by absolute address.
// ===========================================================================

// ---------------------------------------------------------------------------
// Callees, data and call helpers
// ---------------------------------------------------------------------------

/// `0x800704D0(x, y) -> u32`: reports `1` when the `0x10`-unit cell the point
/// falls in differs from the cached one in the SDA pair at
/// `r13 - 0x58D8` / `r13 - 0x58D6` (`0x80429DA8` / `0x80429DAA`), and updates
/// the cache. Returns `0` for a repeat probe of the same cell.
pub(crate) const FN_800704D0_F: usize = 0x8007_04D0;

/// `0x80070BA0(x, y, layer) -> u32`: cell flag probe (bits `0x1`, `0x40`,
/// `0x60`, `0x2000`, `0x819` are the ones this lane tests).
pub(crate) const FN_80070BA0_F: usize = 0x8007_0BA0;

/// `0x80070BF0(x, y, layer) -> u32`: companion probe; the low byte is the
/// surface/cell kind that indexes the two `0x802EF3F0`/`0x802EF488` tables.
pub(crate) const FN_80070BF0_F: usize = 0x8007_0BF0;

/// `0x80070C40(x_word, y_word, layer) -> u32`: inner cell probe taking the two
/// already-truncated `0x10`-unit words.
pub(crate) const FN_80070C40_F: usize = 0x8007_0C40;

/// `0x800706A0(this, kind)`: applies the per-kind response after a walkable hit
/// (clears/re-arms the cell state; not translated here).
pub(crate) const FN_800706A0_F: usize = 0x8007_06A0;

/// `0x8006D8A0(x, y, actor, flags, mode) -> u32`: second step test; the caller
/// raises `0x8400_0000` when it reports a hit.
pub(crate) const FN_8006D8A0_F: usize = 0x8006_D8A0;

/// `0x8006D9B0(x, y, actor, flags, mode) -> u32`: third step test; its own bit
/// word is merged into the result.
pub(crate) const FN_8006D9B0_F: usize = 0x8006_D9B0;

/// `0x8006D120(f1, f32 *value) -> u32`: steps `*value` one cell (`16.0f`) and
/// reports whether the march is finished.
pub(crate) const FN_8006D120_F: usize = 0x8006_D120;

/// `0x80070130(this, mask, mode, x, y) -> u32`: the full cell walk, already
/// translated as `crate::game::stage::d_bc_check_wall_0130`. It is called by address
/// here because that translation takes `f64` coordinates.
pub(crate) const FN_80070130_F: usize = 0x8007_0130;

/// `0x802DCBFC(this, pmf)`: CodeWarrior pointer-to-member forwarder; the
/// three-word descriptor travels in the hidden `r12` register, which
/// `crate::platform` cannot set (see `crate::runtime::cpp::ptmf_scall`).
pub(crate) const FN_802D_CBFC_F: usize = 0x802D_CBFC;

/// `0x802E8614`: thunk of `0x802E4E5C`, the `fmod`-style remainder helper
/// (`(f64 value, f64 modulus) -> f64`).
pub(crate) const FN_802E8614_F: usize = 0x802E_8614;

/// `0x802390D0(m1, m2, 0, 0) -> f32`: paired-single matrix helper; the result
/// is compared against `0.1f` by [`d_bc_check_cancel_wall`].
pub(crate) const FN_802390D0_F: usize = 0x8023_90D0;

/// `0x80355F20`: the three-word pointer-to-member descriptor handed to
/// [`FN_802D_CBFC_F`] by [`d_bc_check_wall_common`] in `r12`.
pub(crate) const PMF_80355F20_F: usize = 0x8035_5F20;

/// `0x802EF3F0`: `(offset, scale)` float pairs, stride `8`, indexed by the
/// surface kind. Entry `0` is `(16.0, -1.0)`, entry `1` `(0.0, 1.0)`.
pub(crate) const TBL_802EF3F0_F: usize = 0x802E_F3F0;

/// `0x802EF488`: the mirrored `(offset, scale)` pair table, stride `8`. Entry
/// `0` is `(0.0, 1.0)`, entry `1` `(16.0, -1.0)`.
pub(crate) const TBL_802EF488_F: usize = 0x802E_F488;

/// `0x802EF570`: the `u16` angle table, stride `2`, indexed by the surface
/// kind and copied into the actor's `+0xC2` word.
pub(crate) const TBL_802EF570_F: usize = 0x802E_F570;

/// `0x8042BCB0` (`r2 - 0x73D0`): four bytes `01 02 00 00`, one per direction
/// index; the per-index mask tested against the actor's `+0xE0` byte.
pub(crate) const TBL_8042BCB0_F: usize = 0x8042_BCB0;

/// `0x8042BC40` (`r2 - 0x7440`) - `0.0f`.
pub(crate) const F32_ZERO_8042BC40_F: usize = 0x8042_BC40;

/// `0x8042BC50` (`r2 - 0x7430`) - the `f64` `19.0` handed to the remainder
/// helper by [`d_bc_check_head_saka`].
pub(crate) const F64_19_8042BC50_F: usize = 0x8042_BC50;

/// `0x8042BC58` (`r2 - 0x7428`) - `16.0f`, the cell stride.
pub(crate) const F32_CELL_8042BC58_F: usize = 0x8042_BC58;

/// `0x8042BC68` (`r2 - 0x7418`) - `1.0f`, the one-cell shift used by
/// [`d_bc_check_wall_one`].
pub(crate) const F32_ONE_8042BC68_F: usize = 0x8042_BC68;

/// `0x8042BC74` (`r2 - 0x740C`) - `4096.0f`, the word-to-cell scale.
pub(crate) const F32_CELL_SCALE_8042BC74_F: usize = 0x8042_BC74;

/// `0x8042BC78` (`r2 - 0x7408`) - `0.1f`, the snap tolerance.
pub(crate) const F32_TOLERANCE_8042BC78_F: usize = 0x8042_BC78;

/// `0x8042BCAC` (`r2 - 0x73D4`) - `0.0625f`, the sixteenth-of-a-cell scale.
pub(crate) const F32_SIXTEENTH_8042BCAC_F: usize = 0x8042_BCAC;

/// Calls a routine that takes only `f1`/`f2` and returns `r3`.
///
/// # Safety
/// `addr` must point to a function with this exact ABI.
pub(crate) unsafe fn call_f32x2_0_F(addr: usize, a: f32, b: f32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32) -> u32);
    function(a, b)
}

/// Calls `(f1, f2, r3) -> r3`.
///
/// # Safety
/// `addr` must point to a function with this exact ABI.
pub(crate) unsafe fn call_f32x2_u32_F(addr: usize, a: f32, b: f32, c: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, u32) -> u32);
    function(a, b, c)
}

/// Calls `(f1, f2, r3, r4, r5) -> r3`.
///
/// # Safety
/// `addr` must point to a function with this exact ABI.
pub(crate) unsafe fn call_f32x2_u32x3_F(addr: usize, a: f32, b: f32, c: u32, d: u32, e: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, f32, u32, u32, u32) -> u32);
    function(a, b, c, d, e)
}

/// Calls `(f1, r3, r4, r5) -> r3`, used for the `r12` descriptor forwarder.
///
/// # Safety
/// `addr` must point to a function with this exact ABI.
pub(crate) unsafe fn call_f32_u32x3_F(addr: usize, a: f32, b: u32, c: u32, d: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, u32, u32, u32) -> u32);
    function(a, b, c, d)
}

/// Calls `(f1, f2) -> f1` and keeps the double result.
///
/// # Safety
/// `addr` must point to a function with this exact ABI.
pub(crate) unsafe fn call_f64x2_f64_F(addr: usize, a: f64, b: f64) -> f64 {
    let function = crate::platform::guest_fn!(addr, fn(f64, f64) -> f64);
    function(a, b)
}

/// Calls `(f1, r3 = f32 *) -> r3`.
///
/// # Safety
/// `addr` must point to a function with this exact ABI and `b` must be a
/// writable `f32`.
pub(crate) unsafe fn call_f32_ptr_u32_F(addr: usize, a: f32, b: usize) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, usize) -> u32);
    function(a, b)
}

/// Calls `(m1, m2, 0, 0) -> f1`.
///
/// # Safety
/// `addr` must point to a function with this exact ABI and both pointers must
/// address the matrix blocks the helper reads.
pub(crate) unsafe fn call_u32x4_f32_F(addr: usize, a: usize, b: usize, c: u32, d: u32) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(usize, usize, u32, u32) -> f32);
    function(a, b, c, d)
}

// ===========================================================================
// Wave 228 - lane A. The two untabled leaves behind the `0x802EF328` policy
// table of the wave-211 lane-C cluster.
//
// The image holds one 6-word run at `0x802EF328..0x802EF340`, not two 3-entry
// tables: the wave-211 lane-C comments split it into `0x802EF328` ("find") and
// `0x802EF334` ("compare"), which are the first and the second half of the same
// array, and the two bodies below fill the slots those comments left unnamed.
//
// | slot | word | body | state |
// |---:|---|---|---|
// | `0` | `0x802EF328` | `0x800647A0` | tabled 212 B, [`d_actor_search_near_player_normal`] |
// | `1` | `0x802EF32C` | `0x80064880` | untabled 400 B, [`find_nearest_player_wrapped_x_80064880`] |
// | `2` | `0x802EF330` | `0x80064880` | same body (mode 2 repeats mode 1) |
// | `3` | `0x802EF334` | `0x80064A40` | untabled 16 B, [`is_less_than_80064a40`] |
// | `4` | `0x802EF338` | `0x80064A50` | tabled 156 B, [`d_actor_get_trg_to_src_dir_loop`] |
// | `5` | `0x802EF33C` | `0x80064A50` | same body (mode 2 repeats mode 1) |
//
// Reach: [`d_actor_set_search_near_player_func`] copies slots `0..=2` into the SDA word
// [`FIND_POLICY_80429CFC`], [`d_actor_set_get_trg_to_src_dir_func`] copies slots `3..=5` into
// [`COMPARE_POLICY_80429D00`], and both are indexed by the mode byte that
// `0x80064B10` latches. The installed words are then called through the tail
// jumps [`d_actor_search_near_player_main`] (`(out, origin) -> actor`) and [`d_actor_get_trg_to_src_dir_main`]
// (`(f32, f32) -> u32`), which is how these two bodies are reached; no direct
// `bl` to either exists in the image.
//
// Measured from `work/dol/main.elf`: `0x80064880` ends at the `blr` at
// `0x80064A0C` (400 B to the `0x80064A10` entry) and `0x80064A40` ends at the
// `blr` at `0x80064A4C` (16 B to the `0x80064A50` entry). Neither address is a
// `functions.tsv` row, which is why Ghidra never exported them.
// ===========================================================================

// ---------------------------------------------------------------------------
// Wave-228 lane-A constants (only `0x80064880` needs them).
// ---------------------------------------------------------------------------

/// Offset inside the world object (`*(u32 *)0x80429DD0`) of the `f32` angular
/// period. `0x80101AA0` wraps against the same word (`lfs f30,-0x160(r3)` after
/// `addis r3,r3,0x9`), and [`d_actor_get_trg_to_src_dir_loop`] halves it into its tolerance.
pub(crate) const ANGLE_PERIOD_OFFSET_A228: usize = 0x8FEA0;

/// `f32 1e9` at `0x8042BB38` (`r2 - 0x7548`): the seed of the best-distance
/// search, i.e. "no candidate yet".
pub(crate) const NEAREST_BEST_INIT_A228: f32 = 1.0e9;

// ---------------------------------------------------------------------------
// 0x80064880 - nearest present player to an origin, with the X angle wrapped
// ---------------------------------------------------------------------------

/// Finds the present player actor closest to `origin` in the wrapped-X/Y plane
/// and returns it, writing the offset to the winner.
///
/// The twin of [`d_actor_search_near_player_normal`] with one difference: X is an angle. The origin X
/// and every candidate centre X are passed through the stage angle wrapper
/// `0x80101AA0`, their difference is normalised into `[-period/2, +period/2]`
/// with at most one `Â±period` shift, and only then squared:
///
/// ```text
/// delta  = wrap(centre_x) - wrap(origin_x)
/// if delta >  period * 0.5 { delta -= period }
/// if delta < -period * 0.5 { delta += period }
/// metric = delta * delta + (centre_y - origin_y) * (centre_y - origin_y)
/// ```
///
/// `period` is the `f32` at `*(world + 0x8FEA0)`, the word [`d_actor_get_trg_to_src_dir_loop`] reads
/// and halves for its angular tolerance, so `// inferred:` this finder exists for
/// the stages whose X axis runs around a loop: it is the mode-1/mode-2 entry of
/// the policy table, where mode 0 keeps the plain [`d_actor_search_near_player_normal`].
///
/// The candidate walk is the same as [`d_actor_search_near_player_normal`]'s: slots `0..4` that
/// resolve through [`da_py_mng_get_player`] and are set in [`SDA_SLOT_MASK_80429CA8`].
/// The difference is the seed: `1e9` instead of the armed radius word, so this
/// finder always returns a winner whenever any slot is present.
///
/// # Original (untabled)
/// - Address: `0x80064880`, 400 B (ends at the `blr` at `0x80064A0C`; the next
///   entry `0x80064A10` is `d_actor_set_get_trg_to_src_dir_func`)
/// - Table: slot 1 and slot 2 of `0x802EF328` (`0x802EF32C`, `0x802EF330`)
/// - Reach: installed into `0x80429CFC` by [`d_actor_set_search_near_player_func`] and called through
///   the tail jump [`d_actor_search_near_player_main`]
/// - Not in `functions.tsv`; no Ghidra export.
///
/// Frame: `stwu r1,-0x90(r1)`, `mflr`, `stfd`/`psq_st` save of `f28..f31`, the
/// `__savegprlr_27` stub `0x802DCD74`, and the mirrored restore plus
/// `0x802DCDC0` before the `blr`. `r27` keeps `out`, `r28` the origin, `r29` the
/// candidate, `r30` the winner and `r31` the constant `1` used to build the
/// `1 << index` presence mask.
///
/// `// observed:` the body calls the centre probe `0x8006CED0` twice with the
/// same two arguments (`r1+0x2C` and then `r1+0x20`) and reads X out of the
/// first block but Y out of the second; both calls produce identical values, so
/// the duplicate is a compiler artefact and is modelled with one probe.
///
/// The wrap call passes `r3 = world + 0x90000`, not the actor; `0x80101AA0`
/// reloads `r13 - 0x58B0` itself and never reads `r3`, so only `f1` matters.
///
/// # Arguments
/// - `out`: two `f32` slots; on a hit they receive `(delta, dy)`.
/// - `origin`: the two-`f32` reference point (`origin[0]` = X angle,
///   `origin[1]` = Y).
///
/// # Returns
/// The winning actor word, or `0` when no slot is present.
///
/// # Side effects
/// Up to four slot lookups, four mask reads, one probe per present slot, two
/// wrap calls per present slot, and two `f32` writes on a hit.
///
/// # Safety
/// Every resolved slot must be readable at `+0xAC..+0xD8` by the probe,
/// `origin` must allow two reads, `out` two writes, and the world object must
/// hold a readable `f32` at `+0x8FEA0`.
///
/// # Confidence
/// high - the loop, both guards, the two period shifts, the metric and the
/// stores are literal; the "angle" reading comes from the shared period word
/// and from the wrapper's own use of it.
pub unsafe fn find_nearest_player_wrapped_x_80064880(out: *mut f32, origin: *const f32) -> u32 {
    let world = platform::read_u32(W97_EFFECT_POS_80429DD0) as usize;
    let period = DBg::at(world).max_screen_width();
    let wrap = crate::platform::guest_fn!(FN_80101AA0_D, fn(u32, f32) -> f32);
    let world_ref = (world + 0x90000) as u32;
    let origin_x = wrap(world_ref, MVec2::at(origin as usize).x());
    let origin_y = MVec2::at(origin as usize).y();

    let mut best = NEAREST_BEST_INIT_A228;
    let mut winner = 0u32;
    let mut index = 0u32;
    while index < 4 {
        let actor = da_py_mng_get_player(index as usize) as usize;
        let bit = (1u8).checked_shl(index).unwrap_or(0);
        if actor != 0 && platform::read_u8(SDA_SLOT_MASK_80429CA8) & bit != 0 {
            let mut centre = crate::platform::GuestLocal::new( [0.0f32; 3]);
            platform::call2(FN_8006CED0_C, centre.as_mut_ptr() as u32, actor as u32);
            let mut delta = wrap(world_ref, centre[0]) - origin_x;
            let half = period * W211_HALF_8042BB3C_D;
            if delta >= 0.0 {
                if delta > half {
                    delta -= period;
                }
            } else if delta < -half {
                delta += period;
            }
            let dy = centre[1] - origin_y;
            let distance = delta * delta + dy * dy;
            if best > distance {
                best = distance;
                MVec2::at(out as usize).set_x(delta);
                MVec2::at(out as usize).set_y(dy);
                winner = actor as u32;
            }
        }
        index += 1;
    }
    winner
}

// ---------------------------------------------------------------------------
// 0x80064A40 - strict "first argument is smaller" compare policy
// ---------------------------------------------------------------------------

/// Mode-0 compare policy: `1` when `a < b`, otherwise `0`.
///
/// Four instructions: `fcmpu cr0,f1,f2`; `mfcr r3`; `rlwinm r3,r3,1,31,31`;
/// `blr`. The rotate takes CR0's LT bit (the top bit of the four-bit field) to
/// bit 31, so the result is exactly `f1 < f2`. `fcmpu` is the unordered compare
/// and sets no ordering bit for a NaN pair, so a NaN produces `0` - the same
/// answer Rust's `<` gives.
///
/// This is the body [`d_actor_get_trg_to_src_dir_main`] reaches in mode 0 and the one
/// [`d_actor_set_get_trg_to_src_dir_func`] installs into [`COMPARE_POLICY_80429D00`].
///
/// # Original (untabled)
/// - Address: `0x80064A40`, 16 B (ends at the `blr` at `0x80064A4C`; the next
///   entry `0x80064A50` is `d_actor_get_trg_to_src_dir_loop`)
/// - Table: slot 3 of `0x802EF328` (`0x802EF334`, the first slot of the
///   "compare" half)
/// - Reach: installed into `0x80429D00` by [`d_actor_set_get_trg_to_src_dir_func`] and called through
///   the tail jump [`d_actor_get_trg_to_src_dir_main`], which forwards `f1`/`f2` untouched
/// - Not in `functions.tsv`; no Ghidra export. The wave-211 lane-C comments
///   already name it as the mode-0 entry (`f1 < f2`), but never translated it.
///
/// # Arguments
/// - `a`, `b`: the two operands, arriving in `f1` and `f2`.
///
/// # Returns
/// `1` when `a < b`, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the body reads no memory.
///
/// # Confidence
/// high - four instructions, and the `mfcr`/`rlwinm` bit extraction is the
/// standard `CR0[LT]` idiom.
pub unsafe fn is_less_than_80064a40(a: f32, b: f32) -> u32 {
    (a < b) as u32
}
// ===========================================================================
// Player-class vtable `0x803084C8`, method array `0x803084D0` (wave 232, lane B)
// ===========================================================================
//
// The actor constructor `0x800460D0` stores `0x803084C8` at `+0x60`
// ([`W92_ACTOR_VTABLE_803084C8`]), so slot `n` of this vtable lives at
// `0x803084C8 + 8 + 4n` and is reached as `vcall(actor, 8 + 4n)`. The table has
// 275 words; slots 0-22 already have translated bodies (either `functions.tsv`
// rows such as `FUN_80046a50` or earlier wave bodies in `game::enemies`,
// `game::worldmap` and `game::player`). One gap hides in that prefix: slot 9
// (`0x80047260`) is a `return 1` stub that the wave-231 src-literal scan counted
// as covered only because a neighbouring doc mentions it in prose, so it is
// translated here too. The run's twelve primary slots are 23-34:
//
// | slot | table word | vtable offset | target | extent | role |
// |---:|---|---:|---|---:|---|
// | 9 | `0x803084F4` | `+0x2C` | `0x80047260` | 8 | constant `1` answer (this pass, gap) |
// | 23 | `0x8030852C` | `+0x64` | `0x80065650` | 4 | empty virtual hook (this pass) |
// | 24 | `0x80308530` | `+0x68` | `0x8001D210` | 8 | constant `1` answer (this pass) |
// | 25 | `0x80308534` | `+0x6C` | `0x8001D200` | 8 | address of the owning-player byte at `+0x38D` (this pass) |
// | 26 | `0x80308538` | `+0x70` | `0x80065620` | 36 | position + `+0xD0` offset pair (this pass) |
// | 27 | `0x8030853C` | `+0x74` | `0x8001D1F0` | 8 | constant `1` answer (this pass) |
// | 28 | `0x80308540` | `+0x78` | `0x80065820` | 4 | empty virtual hook (this pass) |
// | 29 | `0x80308544` | `+0x7C` | `0x8001D1E0` | 4 | empty virtual hook (this pass) |
// | 30 | `0x80308548` | `+0x80` | `0x80065830` | 28 | snapshot the `+0xDC` scale triple into `+0x370` (this pass) |
// | 31 | `0x8030854C` | `+0x84` | `0x80065850` | 4 | empty virtual hook (this pass) |
// | 32 | `0x80308550` | `+0x88` | `0x80065860` | 4 | empty virtual hook (this pass) |
// | 33 | `0x80308554` | `+0x8C` | `0x80065870` | 8 | constant `1` answer (this pass) |
// | 34 | `0x80308558` | `+0x90` | `0x80065880` | 204 | award the `+0x37C` state's score to the owning player (this pass) |
//
// The thirteen bodies measure **336 B** prologue-to-`bclr` (8, 4, 8, 8, 36, 8,
// 4, 4, 28, 4, 4, 8, 204). None is a `functions.tsv` row, so none has a Ghidra
// export; only `0x80065880` is present in the wave-226 prologue-verified corpus
// (204 B, matching the walk). The extents were recovered by recursive descent
// from the table word: conditional branches and intra-function `b` targets are
// followed, `bctrl` (`0x4e800421`) falls through as a virtual call, and the walk
// stops at `bclr 20,0`/`bcctr`/`rfi`. Slots 24/25/27/29/33 sit in a run of
// 8-byte constant/pointer leaves at `0x8001D1C0..0x8001D218`; the words between
// them are alignment padding, not code.
//
// Two table-level facts this pass depends on:
//
// * `+0x38D` is the **owning-player byte** - the wave-211 constructor note in
//   [`s_f_state_id_c_da_rot_objs_base_c_finalize_state`]'s block already records `+0x38D = params & 3`. Slot 25
//   returns that byte's address, and it is the
//   same "slot index byte" dispatch used at `0x800441E0` (see the comment on
//   [`player_ride_check`]).
// * `+0xDC..+0xE4` is the scale triple and `+0x370..+0x378` the effect vector;
//   slot 30 copies the former into the latter, and [`d_actor_calc_eat_in_scale`] performs the
//   reverse copy with a scale factor.

// --- tables read through r2 by slot 34 -------------------------------------

/// `0x8042BB58` (`r2 - 0x7528`) - two-word colour-row table indexed by the
/// `+0x37C` state word. `// observed:` the words read `1, 4`, then the float
/// `40.0f` starts at `0x8042BB68`.
pub(crate) const TEXT_ROWS_8042BB58_B232: usize = 0x8042_BB58;

/// `0x8042BB60` (`r2 - 0x7520`) - two-word score table indexed by the same
/// state word. `// observed:` the words read `200, 1000`.
pub(crate) const POINTS_8042BB60_B232: usize = 0x8042_BB60;

/// `0x8042BB68` (`r2 - 0x7518`) - `f32 40.0` added to the source Y before the
/// score text is drawn. It is the same word slot 34 also uses as its "above the
/// item" lift.
pub(crate) const SCORE_LIFT_8042BB68_B232: f32 = 40.0;

/// `0x80429FB0` (`r13 - 0x56D0`) - pointer to the per-player stat block that
/// [`d_multi_mng_inc_enemy_down`] increments at `+0x38`.
pub(crate) const SDA_PLAYER_STATS_80429FB0_B232: usize = 0x8042_9FB0;

// ---------------------------------------------------------------------------
// 0x80047260 - table slot 9 (vtable +0x2C): constant `1` answer
// ---------------------------------------------------------------------------

/// Always answers `1`.
///
/// This is the one gap inside slots 0-22: the earlier waves translated the
/// neighbouring world-map slots but only *named* this stub in prose (slot 10's
/// doc says "the next body is the `return 1` stub at `0x80047260`"). It is a
/// real 8-byte body, reached through the actor class vtable slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80047260`, 8 B (`li r3,1`; `bclr` at `0x80047264`; padding up
///   to `0x80047270`)
/// - Table: slot 9 of `0x803084D0`, i.e. vtable offset `+0x2C`
/// - Reach: `vcall(actor, 0x2C)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::draw()`
pub unsafe fn da_pl_base_draw() -> u32 {
    1
}

// ---------------------------------------------------------------------------
// 0x80065650 - table slot 23 (vtable +0x64): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// # Original (untabled)
/// - Address: `0x80065650`, 4 B (one `bclr`; 12 padding bytes up to `0x80065660`)
/// - Table: slot 23 of `0x803084D0`, i.e. vtable offset `+0x64`
/// - Reach: `vcall(actor, 0x64)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read. The body is a bare return, so the original signature is only
/// constrained by its vtable neighbours (`(this)` by convention).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
pub unsafe fn noop_80065650() {}

// ---------------------------------------------------------------------------
// 0x8001D210 - table slot 24 (vtable +0x68): constant `1` answer
// ---------------------------------------------------------------------------

/// Always answers `1`.
///
/// # Original (untabled)
/// - Address: `0x8001D210`, 8 B (`li r3,1`; `bclr`)
/// - Table: slot 24 of `0x803084D0`, i.e. vtable offset `+0x68`
/// - Reach: `vcall(actor, 0x68)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
pub unsafe fn return_1_8001d210() -> u32 {
    1
}

// ---------------------------------------------------------------------------
// 0x8001D200 - table slot 25 (vtable +0x6C): owning-player byte address
// ---------------------------------------------------------------------------

/// Returns `this + 0x38D`, the address of the owning-player byte.
///
/// `+0x38D` is written from `params & 3` by the actor constructor, and
/// `0x800441E0` calls this slot to read the same byte as a signed slot index.
/// Slot 34 below is another caller: it dereferences the result as `i8` and uses
/// `-1` (`0xFF`) as "no owning player". This is why the body is a plain
/// `addi r3,r3,0x38D` with no load.
///
/// # Original (untabled)
/// - Address: `0x8001D200`, 8 B (`addi r3,r3,909`; `bclr`)
/// - Table: slot 25 of `0x803084D0`, i.e. vtable offset `+0x6C`
/// - Reach: `vcall(actor, 0x6C)`, e.g. from [`award_score_and_request_delete_80065880`] and `0x800441E0`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `this`: the actor.
///
/// # Returns
/// `this + 0x38D`, the address of the owning-player byte.
///
/// # Side effects
/// None.
///
/// # Safety
/// The returned address is only meaningful while `this` is live; it is not
/// dereferenced here.
///
/// # Confidence
/// high - the offset is literal and the neighbouring vtable uses it as the
/// slot-index byte.
pub unsafe fn forward_8001d200(this: usize) -> usize {
    this + 0x38D
}

// ---------------------------------------------------------------------------
// 0x80065620 - table slot 26 (vtable +0x70): position plus +0xD0 offset
// ---------------------------------------------------------------------------

/// Writes `(source + 0xD0)` added to the source position pair into `out`.
///
/// `+0xAC`/`+0xB0` are the scene X/Y, and `+0xD0`/`+0xD4` hold the X/Y offset
/// added to them. The body loads both pairs before storing, so the result is
/// `out[0] = X + dX`, `out[1] = Y + dY`; the Z half is not touched.
///
/// # Original (untabled)
/// - Address: `0x80065620`, 36 B (ends at the `bclr` at `0x80065640`; 12
///   padding bytes up to `0x80065650`)
/// - Table: slot 26 of `0x803084D0`, i.e. vtable offset `+0x70`
/// - Reach: `vcall(actor, 0x70)` with `r3 = out`, `r4 = source`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `out`: two `f32` slots receiving the offset position.
/// - `source`: the actor whose `+0xAC`/`+0xB0` and `+0xD0`/`+0xD4` are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two `f32` writes through `out`.
///
/// # Safety
/// `source` must allow the four `f32` reads and `out` the two writes; the
/// two ranges must not alias in a way the original did not intend.
///
/// # Confidence
/// high - all four loads, both adds and both stores are literal.
pub unsafe fn forward_80065620(out: usize, source: usize) {
    let x = DBaseActor::at(source).pos().x() + DBaseActor::at(source).center_offset().x();
    let y = DBaseActor::at(source).pos().y() + DBaseActor::at(source).center_offset().y();
    MVec2::at(out).set_x(x);
    MVec2::at(out).set_y(y);
}

// ---------------------------------------------------------------------------
// 0x8001D1F0 - table slot 27 (vtable +0x74): constant `1` answer
// ---------------------------------------------------------------------------

/// Always answers `1`.
///
/// # Original (untabled)
/// - Address: `0x8001D1F0`, 8 B (`li r3,1`; `bclr`)
/// - Table: slot 27 of `0x803084D0`, i.e. vtable offset `+0x74`
/// - Reach: `vcall(actor, 0x74)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
pub unsafe fn return_1_8001d1f0() -> u32 {
    1
}

// ---------------------------------------------------------------------------
// 0x80065820 - table slot 28 (vtable +0x78): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// # Original (untabled)
/// - Address: `0x80065820`, 4 B (one `bclr`; 12 padding bytes up to `0x80065830`)
/// - Table: slot 28 of `0x803084D0`, i.e. vtable offset `+0x78`
/// - Reach: `vcall(actor, 0x78)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
pub unsafe fn noop_80065820() {}

// ---------------------------------------------------------------------------
// 0x8001D1E0 - table slot 29 (vtable +0x7C): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// # Original (untabled)
/// - Address: `0x8001D1E0`, 4 B (one `bclr`; 12 padding bytes up to `0x8001D1F0`)
/// - Table: slot 29 of `0x803084D0`, i.e. vtable offset `+0x7C`
/// - Reach: `vcall(actor, 0x7C)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
pub unsafe fn noop_8001d1e0() {}

// ---------------------------------------------------------------------------
// 0x80065830 - table slot 30 (vtable +0x80): snapshot the scale triple
// ---------------------------------------------------------------------------

/// Copies the scale triple `+0xDC..+0xE4` into the effect vector
/// `+0x370..+0x378`.
///
/// All three loads happen before the stores, so the copy is
/// overlap-independent as long as the two triples do not alias. The reverse
/// direction is [`d_actor_calc_eat_in_scale`], which then scales the copy by interface slot
/// `+0xA8`.
///
/// # Original (untabled)
/// - Address: `0x80065830`, 28 B (ends at the `bclr` at `0x80065848`; 8 padding
///   bytes up to `0x80065850`)
/// - Table: slot 30 of `0x803084D0`, i.e. vtable offset `+0x80`
/// - Reach: `vcall(actor, 0x80)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `this`: the actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three `f32` writes at `+0x370..+0x378`.
///
/// # Safety
/// `this` must allow the six `f32` accesses.
///
/// # Confidence
/// high - three loads, three stores, no arithmetic.
pub unsafe fn save_scale_to_370_80065830(this: usize) {
    let scale_x = DBaseActor::at(this as usize).scale().x();
    let scale_y = DBaseActor::at(this as usize).scale().y();
    let scale_z = DBaseActor::at(this as usize).scale().z();
    DActor::at(this as usize).unk_370().set_x(scale_x);
    DActor::at(this as usize).unk_370().set_y(scale_y);
    DActor::at(this as usize).unk_370().set_z(scale_z);
}

// ---------------------------------------------------------------------------
// 0x80065850 - table slot 31 (vtable +0x84): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// # Original (untabled)
/// - Address: `0x80065850`, 4 B (one `bclr`; 12 padding bytes up to `0x80065860`)
/// - Table: slot 31 of `0x803084D0`, i.e. vtable offset `+0x84`
/// - Reach: `vcall(actor, 0x84)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
pub unsafe fn noop_80065850() {}

// ---------------------------------------------------------------------------
// 0x80065860 - table slot 32 (vtable +0x88): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// # Original (untabled)
/// - Address: `0x80065860`, 4 B (one `bclr`; 12 padding bytes up to `0x80065870`)
/// - Table: slot 32 of `0x803084D0`, i.e. vtable offset `+0x88`
/// - Reach: `vcall(actor, 0x88)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
pub unsafe fn noop_80065860() {}

// ---------------------------------------------------------------------------
// 0x80065870 - table slot 33 (vtable +0x8C): constant `1` answer
// ---------------------------------------------------------------------------

/// Always answers `1`.
///
/// # Original (untabled)
/// - Address: `0x80065870`, 8 B (`li r3,1`; `bclr`)
/// - Table: slot 33 of `0x803084D0`, i.e. vtable offset `+0x8C`
/// - Reach: `vcall(actor, 0x8C)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
pub unsafe fn return_1_80065870() -> u32 {
    1
}

// ---------------------------------------------------------------------------
// 0x80065880 - table slot 34 (vtable +0x90): award the state's score
// ---------------------------------------------------------------------------

/// Awards the score attached to the `+0x37C` state to the owning player.
///
/// The body first reads the state word `this + 0x37C`. State `2` means "already
/// awarded" and jumps straight to the tail mark-and-return; every other state
/// runs the award path:
///
/// 1. build the text anchor `(item[+0xAC], item[+0xB0] + 40.0f, item[+0xB4])`
///    on the stack (`stfs` order is X, Y, Z at `r1+8`, `r1+0xC`, `r1+0x10`);
/// 2. ask the collected item's class slot `+0x6C` for the owning-player byte
///    address and read it as an `i8` (on this same vtable that is
///    [`forward_8001d200`], i.e. `item + 0x38D`, the `params & 3` byte);
/// 3. draw the score text through `0x800B3540(anchor, rows[state], player, 0)`,
///    where `rows` is [`TEXT_ROWS_8042BB58_B232`] (`1` for state 0, `4` for
///    state 1) and `player` doubles as the colour row - `-1` becomes
///    `0xFFFFFFFF`, the "fallback colour" sentinel of `0x800B3540`;
/// 4. when `player != -1`, add `points[state]` (200 or 1000 from
///    [`POINTS_8042BB60_B232`]) to the running total via [`da_py_mng_add_score`] and
///    bump that player's `+0x38` counter via `0x800CEA20`;
/// 5. tail-call `0x80162510(this)` (mark this node and its `+0x14` child chain)
///    and answer `1`.
///
/// `// inferred:` the pair is a "collected something worth the state's score"
/// handler: the `+0x37C` state picks the 200/1000 award, the item's owning-player
/// byte picks the recipient and the text colour, and step 5 reuses the actor
/// teardown marker that the wave-231 heap bodies also call. The literal shape is
/// certain; the names of the state values are not.
///
/// # Original (untabled)
/// - Address: `0x80065880`, 204 B (ends at the `bclr` at `0x80065948`; the next
///   entry `0x80065950` is the `+0x370 -> +0xDC` copy)
/// - Table: slot 34 of `0x803084D0`, i.e. vtable offset `+0x90`
/// - Reach: `vcall(actor, 0x90)` with `r3 = this`, `r4 = item`
/// - Wave-226 corpus size 204 B, matching the recursive-descent extent
/// - Not in `functions.tsv`; no Ghidra export
///
/// Frame: `stwu r1,-0x20(r1)`, `mflr`, two callee-saved words and the mirrored
/// restore; `r30` keeps `this`, `r31` the owning-player byte. The virtual call
/// is `lwz r12,0x60(item)` / `lwz r12,0x6C(r12)` / `mtspr CTR` / `bctrl`, and
/// the two `extsb` instructions sign-extend the same byte for the row argument
/// and for the `-1` test.
///
/// # Arguments
/// - `this`: the award owner; reads `+0x37C` and passes itself to `0x80162510`.
/// - `item`: the collected object; reads `+0xAC..+0xB4`, `+0x60` and dispatches
///   slot `+0x6C`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Up to one text draw, one running-total write, one player counter increment,
/// and the `0x80162510` mark. The mark sets `+0x0B` and runs the node's `+0x38`
/// virtual before recursing into its `+0x14` chain.
///
/// # Safety
/// `this` must be a live actor with a readable `+0x37C`; `item` must be live
/// with readable `+0xAC..+0xB4` and a valid class vtable at `+0x60` whose
/// `+0x6C` slot returns a readable byte pointer; the text system, the running
/// total `0x80429CC0` and the player stat block at `0x80429FB0` must be live.
///
/// # Confidence
/// medium - every load, add, call, branch and store is literal; the "score
/// award" reading rests on the 200/1000 table, the shared score adder
/// [`da_py_mng_add_score`] and the colour-row sentinel of `0x800B3540`.
pub unsafe fn award_score_and_request_delete_80065880(this: usize, item: usize) -> u32 {
    let state = DActor::at(this as usize).unk_37c();
    if state != 2 {
        let mut anchor = crate::platform::GuestLocal::new( [
            DBaseActor::at(item).pos().x(),
            DBaseActor::at(item).pos().y() + SCORE_LIFT_8042BB68_B232,
            DBaseActor::at(item).pos().z(),
        ]);
        let index = call_actor_slot1(item, 0x6C) as usize;
        let player = ActUnk80059030Index::at(index).unk_0() as i8;
        let row = player as i32 as u32;
        crate::game::stage::d_game_com_create_small_score(
            anchor.as_mut_ptr() as u32,
            platform::read_u32(TEXT_ROWS_8042BB58_B232 + state as usize * 4),
            row,
            0,
        );
        if player != -1 {
            da_py_mng_add_score(
                platform::read_u32(POINTS_8042BB60_B232 + state as usize * 4) as i32,
                row,
            );
            crate::game::stage::d_multi_mng_inc_enemy_down(
                platform::read_u32(SDA_PLAYER_STATS_80429FB0_B232) as usize,
                row,
            );
        }
    }
    crate::resource::registry::f_base_delete_request(this);
    1
}


// ===========================================================================
// Player-class vtable `0x803084C8`, method array `0x803084D0` (wave 233, lane B)
// ===========================================================================
//
// Continuation of the wave-232 lane B run. That pass covered slot 9 and slots
// 23-34; this one takes the next twelve slots that still have no translated
// body anywhere in `src`: **39, 42, 44, 48, 49, 50, 51, 52, 53, 54, 55, 56**.
// Slots 35, 40, 41 are `functions.tsv` rows and slots 36, 37, 38, 43, 45, 46,
// 47 already have real `fn_<addr>` definitions (in `game::worldmap`); a prose
// mention such as the constant reference to `0x80065970` in `game::enemies`
// does not count as coverage.
//
// | slot | table word | vtable offset | target | extent | role |
// |---:|---|---:|---|---:|---|
// | 39 | `0x8030856C` | `+0xA4` | `0x80065970` | 144 | copy an owner-query matrix, translate it and keep X/Y |
// | 42 | `0x80308578` | `+0xB0` | `0x80065660` | 84 | spawn `"Wm_en_burst_s"` above the object's position |
// | 44 | `0x80308580` | `+0xB8` | `0x8001D1D0` | 4 | empty virtual hook |
// | 48 | `0x80308590` | `+0xC8` | `0x80065CC0` | 248 | ground-tier gated effect `0x282` |
// | 49 | `0x80308594` | `+0xCC` | `0x80065DC0` | 244 | effect `0x284` plus one of two sounds |
// | 50 | `0x80308598` | `+0xD0` | `0x80065EC0` | 244 | effect `0x283` plus one of two sounds |
// | 51 | `0x8030859C` | `+0xD4` | `0x80046DF0` | 4 | empty virtual hook |
// | 52 | `0x803085A0` | `+0xD8` | `0x800588F0` | 4 | empty virtual hook |
// | 53 | `0x803085A4` | `+0xDC` | `0x800588E0` | 4 | empty virtual hook |
// | 54 | `0x803085A8` | `+0xE0` | `0x80020BE0` | 8 | constant `0` answer |
// | 55 | `0x803085AC` | `+0xE4` | `0x80056BC0` | 8 | store the argument at `+0x1090` |
// | 56 | `0x803085B0` | `+0xE8` | `0x80056D40` | 8 | constant `2` answer |
//
// The twelve bodies measure **1004 B** prologue-to-`bclr`
// (144, 84, 4, 248, 244, 244, 4, 4, 4, 8, 8, 8). None is a `functions.tsv` row,
// so none has a Ghidra export and none gets a `ledger/agents/` entry. The four
// large bodies appear in the wave-226 prologue-verified corpus with exactly the
// measured sizes (144, 84, 248, 244, 244); the eight 4/8-byte leaves are not in
// it. Extents come from the same recursive-descent walker the wave-232 pass
// used: conditional branches and intra-function `b` targets are followed,
// `bctrl` falls through, and the walk stops at `bclr 20,0`/`bcctr`/`rfi`.
//
// These bodies are **shared**: the same twelve addresses also fill slots of the
// WorldMap vtable `0x80325420` (39/42/44/48/49/50), the `dEn_c` vtable
// `0x80314060` (39/42/44/48) and the `WM_PLAYER_VTABLE` `0x80326794`
// (39/42/44/48/49/50/54/55/56), so the translations in this module describe the
// same code those class vtables dispatch to.
//
// SDA bases are this module's usual `r2 = 0x80433080` and `r13 = 0x8042F680`.
// The three `r13` words (`0x80429EE8`, `0x80429D60`, `0x80429DD0`) are already
// named by the wave-97 constants [`W97_EFFECT_MANAGER_80429EE8`],
// [`W97_EFFECT_OWNER_80429D60`] and [`W97_EFFECT_POS_80429DD0`], and the three
// callees `0x800929F0`, `0x80198C30`, `0x80078410` (`0x8006A4B0` as well) are
// the same ones [`begin_yogan_splash`] drives. Those constants are reused rather than
// duplicated.

// --- small-data floats read by this run ------------------------------------

/// `0x8042BB80` (`r2 - 0x7500`) - `f32 6500.0`, the Z written into the three
/// effect positions of slots 48, 49 and 50.
pub(crate) const E_EFFECT_Z_8042BB80_B233: f32 = 6500.0;

/// `0x8042BB6C` (`r2 - 0x7514`) - `f32 10.0`, the X of the translation matrix
/// slot 39 concatenates with the owner-query matrix.
pub(crate) const E_TRANSLATE_X_8042BB6C_B233: f32 = 10.0;

/// `0x8042BB70` (`r2 - 0x7510`) - `f32 -7.0`, the Y of that translation.
pub(crate) const E_TRANSLATE_Y_8042BB70_B233: f32 = -7.0;

/// `0x8042BB2C` (`r2 - 0x7554`) - `f32 0.0`, the Z of that translation.
pub(crate) const E_TRANSLATE_Z_8042BB2C_B233: f32 = 0.0;

/// `0x8042BB54` (`r2 - 0x752C`) - `f32 4.0`, the lift slot 42 adds to the Y of
/// the spawn position.
pub(crate) const E_LIFT_8042BB54_B233: f32 = 4.0;

/// `0x8042BB28` (`r2 - 0x7558`) - `f32 1.0`, the threshold that selects the
/// second of the two sound ids in slots 49 and 50.
pub(crate) const E_THRESHOLD_8042BB28_B233: f32 = 1.0;

/// `0x80309F5C` - `"Wm_en_burst_s"`, the named 2-D effect slot 42 spawns.
/// `// observed:` the `lis 0x8031` / `addi -0x60A4` pair resolves to this
/// address and the bytes read `57 6D 5F 65 6E 5F 62 75 72 73 74 5F 73 00`.
pub(crate) const E_EFFECT_WM_EN_BURST_S_80309F5C: usize = 0x8030_9F5C;

// ---------------------------------------------------------------------------
// 0x80065970 - table slot 39 (vtable +0xA4): translated owner position
// ---------------------------------------------------------------------------

/// Copies a 3x4 matrix from the owner-query call, concatenates it with a
/// translation of `(10.0, -7.0, 0.0)` and writes the resulting X and Y into the
/// actor position at `+0xAC`/`+0xB0`.
///
/// 1. `0x80152520(source, r1+0x50)` forwards a `+0x50` virtual query
///    `(owner, out, 0x10)` to `source`'s `+0x14D8` owner, i.e.
///    [`crate::game::yoshi::da_yoshi_get_mouth_mtx`]; the destination is the 0x30-byte
///    matrix at `r1+0x50`;
/// 2. `0x801C0BD0(10.0, -7.0, 0.0, r1+0x20)` builds the matching translation
///    matrix ([`crate::runtime::dvd::psmtx_trans`]);
/// 3. `0x801C0540(r1+0x50, r1+0x20, r1+0x50)` stores the product back in place
///    ([`crate::runtime::dvd::psmtx_concat`], row-major 3x4, translation in the
///    fourth word of each row);
/// 4. the translation words `+0x0C` and `+0x1C` of the product become `+0xAC`
///    and `+0xB0`. **`+0xB4` is not written** - this update is X/Y only, the
///    same shape as slot 26 of this vtable.
///
/// The tail of the body copies the same triple into two six-word stack slots at
/// `r1+8` and `r1+0x14` (`f0/f1/f2` and their `f3/f4/f5` duplicates) that
/// nothing reads before the frame is released; they are a compiler spill and are
/// omitted here.
///
/// # Original (untabled)
/// - Address: `0x80065970`, 144 B (ends at the `bclr` at `0x800659FC`; the next
///   known body starts at `0x80065A00`)
/// - Table: slot 39 of `0x803084D0`, i.e. vtable offset `+0xA4`; also slot 39 of
///   `0x80325420`, `0x80314060` and `0x80326794`
/// - Reach: `vcall(actor, 0xA4)` with `r3 = this`, `r4 = source`
/// - Wave-226 corpus size 144 B, matching the recursive-descent extent
/// - Not in `functions.tsv`; no Ghidra export
///
/// Frame: `stwu r1,-0x90(r1)`, `mflr`, saves `r31` and restores both; `r31`
/// keeps `this`, `r4` is forwarded straight into `0x80152520`.
///
/// # Arguments
/// - `this`: the player-class actor; writes `+0xAC` and `+0xB0`.
/// - `source`: object handed to `0x80152520`, whose `+0x14D8` owner must expose
///   the `+0x50` query.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two `f32` writes into the actor, plus the owner query and the matrix work on
/// the stack.
///
/// # Safety
/// `this` must be writable at `+0xAC`/`+0xB0`; `source` must be live with a
/// valid `+0x14D8` owner and a `+0x50` method that fills 0x30 bytes at the
/// buffer, and the two matrix helpers must be usable.
///
/// # Confidence
/// medium - every offset, constant and call is literal; `// inferred:` the
/// 0x10 argument of `0x80152520` selects the query and the destination is the
/// full 0x30-byte matrix (only the first 0x10 bytes are provably written by the
/// forwarding body), and the "owner position" reading rests on the resulting
/// X/Y stores.
pub unsafe fn forward_80065970(this: usize, source: usize) {
    // observed: the query target at r1+0x50 is consumed as a 3x4 matrix.
    let mut query = crate::platform::GuestLocal::new( [0u32; 12]);
    let mut translation = crate::platform::GuestLocal::new( [0u32; 12]);
    crate::game::yoshi::da_yoshi_get_mouth_mtx(source, query.as_mut_ptr() as u32);
    crate::runtime::dvd::psmtx_trans(
        E_TRANSLATE_X_8042BB6C_B233,
        E_TRANSLATE_Y_8042BB70_B233,
        E_TRANSLATE_Z_8042BB2C_B233,
        translation.as_mut_ptr() as usize,
    );
    crate::runtime::dvd::psmtx_concat(
        query.as_mut_ptr() as usize,
        translation.as_mut_ptr() as usize,
        query.as_mut_ptr() as usize,
    );
    DBaseActor::at(this as usize).pos().set_x(f32::from_bits(query[3]));
    DBaseActor::at(this as usize).pos().set_y(f32::from_bits(query[7]));
}

// ---------------------------------------------------------------------------
// 0x80065660 - table slot 42 (vtable +0xB0): spawn "Wm_en_burst_s"
// ---------------------------------------------------------------------------

/// Spawns the named 2-D effect `"Wm_en_burst_s"` at the object's position,
/// 4.0 units higher.
///
/// `0x8006CED0(r1+8, this)` fills the three `f32` position
/// ([`d_base_actor_get_center_pos_8006ced0`]: the `+0xAC..+0xB4` position plus the `+0xD0..+0xD8`
/// offset), the Y is lifted by `4.0` from `0x8042BB54`, and
/// `0x8016C890(0x80309F5C, 0, r1+8, 0, 0)` spawns the effect
/// ([`crate::resource::registry::m_ef_create_effect`]) with the name pointer as its
/// first request word and the little struct as its transform.
///
/// `// inferred:` the effect name is the `"Wm_en_burst_s"` object-burst effect,
/// and the twelve-byte stack block is the effect transform; the original passes
/// exactly that pointer as the third request word.
///
/// # Original (untabled)
/// - Address: `0x80065660`, 84 B (ends at the `bclr` at `0x800656B0`; 4 padding
///   bytes up to `0x800656B8`)
/// - Table: slot 42 of `0x803084D0`, i.e. vtable offset `+0xB0`; also slot 42 of
///   `0x80325420`, `0x80314060` and `0x80326794`
/// - Reach: `vcall(actor, 0xB0)`
/// - Wave-226 corpus size 84 B, matching the recursive-descent extent
/// - Not in `functions.tsv`; no Ghidra export
///
/// Frame: `stwu r1,-0x20(r1)`, `mflr`, the LR word at `r1+0x24`; `r3` is moved
/// into `r4` for the position query and `r3` is reused for the name.
///
/// # Arguments
/// - `this`: the actor whose position is queried.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One position query, one named effect spawn and the twelve-byte stack block.
///
/// # Safety
/// `this` must be readable through `+0xD8`; the effect dispatcher behind
/// `0x8016C890` must be initialised.
///
/// # Confidence
/// medium - the call order, the name address, the `4.0` lift and all four zero
/// arguments are literal; the effect/transform roles are inferred from the
/// `0x8016C890` signature.
pub unsafe fn forward_80065660(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    d_base_actor_get_center_pos_8006ced0(position.as_mut_ptr() as usize, this);
    position[1] = (f32::from_bits(position[1]) + E_LIFT_8042BB54_B233).to_bits();
    crate::resource::registry::m_ef_create_effect(
        E_EFFECT_WM_EN_BURST_S_80309F5C as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x8001D1D0 - table slot 44 (vtable +0xB8): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// # Original (untabled)
/// - Address: `0x8001D1D0`, 4 B (one `bclr`; 12 zero bytes up to `0x8001D1E0`,
///   the slot-29 `bclr`; the slot-25 getter is at `0x8001D200`)
/// - Table: slot 44 of `0x803084D0`, i.e. vtable offset `+0xB8`; also slot 44 of
///   `0x80325420`, `0x80314060` and `0x80326794`
/// - Reach: `vcall(actor, 0xB8)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
pub unsafe fn noop_8001d1d0() {}

// ---------------------------------------------------------------------------
// 0x80065CC0 - table slot 48 (vtable +0xC8): ground-tier effect 0x282
// ---------------------------------------------------------------------------

/// Posts the `0x282` effect at `(point.x, point.y, 6500.0)` with the tier flag
/// folded into the variant word, then plays sound tag `6`.
///
/// The body is the same shape as the platform landing effect
/// [`crate::game::bases::landing_effects`]:
///
/// 1. `0x80076530(point.x, point.y, this[+0x38F], this[+0x2D1], 0)` classifies
///    how far the point sits above the ground ([`crate::game::stage::d_bc_check_water_depth`]);
/// 2. the variant word is `(tier < 3) | (this[+0x38F] << 16)`; `cmpi r3,3` +
///    `bf cr0.lt` sets the low bit only below the cut;
/// 3. `0x800929F0(manager, position, variant, -1, scale)` posts the effect
///    record, the scale triple being the incoming `f32` repeated three times;
/// 4. `0x8006A4B0(record, position)` builds the eight-byte descriptor
///    ([`d_audio_cvt_snd_objct_pos_8006a4b0`]), `0x80198C30(owner, 0x282, record, 0)` binds it
///    ([`crate::audio::ax::snd_objct_cmn_map_start_sound`]);
/// 5. `0x80078410(position.x, position.y, 0x80429DD0, 6)` plays the matching
///    sound ([`crate::game::stage::d_bg_set_water_in_wave`]).
///
/// `// inferred:` the `f32` argument is the effect scale - the original stores
/// its `frsp` conversion into the three-word scale block the post reads.
///
/// # Original (untabled)
/// - Address: `0x80065CC0`, 248 B (ends at the `bclr` at `0x80065DB4`; 12 bytes
///   up to `0x80065DC0`, the slot-49 body)
/// - Table: slot 48 of `0x803084D0`, i.e. vtable offset `+0xC8`; also slot 48 of
///   `0x80325420`, `0x80314060` and `0x80326794`
/// - Reach: `vcall(actor, 0xC8)` with `r3 = this`, `r4 = point`, `f1 = scale`
/// - Wave-226 corpus size 248 B, matching the recursive-descent extent
/// - Not in `functions.tsv`; no Ghidra export
///
/// Frame: `stwu r1,-0x50(r1)`, `mflr`, saves `f31`, `r31`, `r30` and restores
/// them; position at `r1+0x28`, scale triple at `r1+0x10`, report at `r1+8`.
/// The duplicate triple at `r1+0x1C` is never read and is omitted.
///
/// # Arguments
/// - `this`: the player-class actor; `+0x38F` is the owner mask byte and
///   `+0x2D1` the variant byte.
/// - `point`: readable `f32` pair - the X/Y of the effect.
/// - `scale`: the uniform effect scale.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One ground query, one effect post, one descriptor bind, one sound call and
/// the three stack blocks.
///
/// # Safety
/// `this` must be readable at `+0x38F`/`+0x2D1`, `point` readable for eight
/// bytes, and the effect/sound managers behind the three `r13` words live.
///
/// # Confidence
/// medium - every constant, offset, tier test and call is literal; the scale
/// and the manager word roles are inferred from the sibling landing effect.
/// Delegates to [`crate::game::worldmap::post_contact_effect_at_point_80065cc0`], the canonical owner of this address.
pub unsafe fn post_contact_effect_at_point_80065cc0(this: usize, point: usize, scale: f32) {
    // canonical: crate::game::worldmap::post_contact_effect_at_point_80065cc0 owns this address.
    crate::game::worldmap::post_contact_effect_at_point_80065cc0(this, point, scale);
}

// ---------------------------------------------------------------------------
// 0x80065DC0 - table slot 49 (vtable +0xCC): effect 0x284 and sound 0x10/0x0E
// ---------------------------------------------------------------------------

/// Posts the `0x284` effect with the fixed variant `4` and plays sound tag
/// `0x10` when the incoming `f32` is at least `1.0`, `0x0E` otherwise.
///
/// Same five-step shape as [`post_contact_effect_at_point_80065cc0`]; the differences are that the point
/// is taken from the argument block unchanged, the variant word is
/// `this[+0x38F] << 16 | 4`, there is no ground query, and the sound tag is
/// chosen by `fcmpo f1, 1.0` (`blt` selects `0x0E`).
///
/// `// inferred:` the `f32` argument is the effect scale (the `frsp` conversion
/// feeds the three-word scale block); the `1.0` compare is the "strong hit"
/// test that swaps the sound.
///
/// # Original (untabled)
/// - Address: `0x80065DC0`, 244 B (ends at the `bclr` at `0x80065EB0`; 12 bytes
///   up to `0x80065EC0`, the slot-50 body)
/// - Table: slot 49 of `0x803084D0`, i.e. vtable offset `+0xCC`; also slot 49 of
///   `0x80325420` and `0x80326794`
/// - Reach: `vcall(actor, 0xCC)` with `r3 = this`, `r4 = point`, `f1 = scale`
/// - Wave-226 corpus size 244 B, matching the recursive-descent extent
/// - Not in `functions.tsv`; no Ghidra export
///
/// Frame: `stwu r1,-0x50(r1)`, `mflr`, saves `f31`, `r31`, `r30`; position at
/// `r1+0x28`, scale triple at `r1+0x10`, report at `r1+8`. The duplicate triple
/// at `r1+0x1C` is never read and is omitted.
///
/// # Arguments
/// - `this`: the player-class actor; `+0x38F` is the owner mask byte.
/// - `point`: readable `f32` pair.
/// - `scale`: the uniform effect scale and the `1.0` compare operand.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One effect post, one descriptor bind and one sound call.
///
/// # Safety
/// `this` readable at `+0x38F`, `point` readable for eight bytes, and the
/// effect/sound managers behind the three `r13` words live.
///
/// # Confidence
/// medium - all ids, the compare and the branch direction are literal; the
/// scale role is inferred from the sibling bodies.
pub unsafe fn post_effect_and_sound_at_point_80065dc0(this: usize, point: usize, scale: f32) {
    let x = MVec2::at(point).x();
    let y = MVec2::at(point).y();
    let mut position = crate::platform::GuestLocal::new( [x, y, E_EFFECT_Z_8042BB80_B233]);
    let mut scale_words = crate::platform::GuestLocal::new( [scale; 3]);
    let mask = DActor::at(this as usize).layer() as u32;
    platform::call5(
        W97_EFFECT_POST_800929F0,
        platform::read_u32(W97_EFFECT_MANAGER_80429EE8),
        position.as_mut_ptr() as u32,
        (mask << 16) | 4,
        0xFFFF_FFFF,
        scale_words.as_mut_ptr() as u32,
    );
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    d_audio_cvt_snd_objct_pos_8006a4b0(record.as_mut_ptr() as usize, position.as_mut_ptr() as usize);
    crate::audio::ax::snd_objct_cmn_map_start_sound(
        platform::read_u32(W97_EFFECT_OWNER_80429D60),
        0x284,
        record.as_mut_ptr() as u32,
        0,
    );
    let sound = if scale >= E_THRESHOLD_8042BB28_B233 {
        0x10
    } else {
        0x0E
    };
    w97_call_f64_f64_u32_u32(
        W97_EFFECT_SOUND_80078410,
        x as f64,
        y as f64,
        platform::read_u32(W97_EFFECT_POS_80429DD0),
        sound,
    );
}

// ---------------------------------------------------------------------------
// 0x80065EC0 - table slot 50 (vtable +0xD0): effect 0x283 and sound 0x17/0x15
// ---------------------------------------------------------------------------

/// Posts the `0x283` effect with the fixed variant `6` and plays sound tag
/// `0x17` when the incoming `f32` is below `1.0`, `0x15` otherwise (verified:
/// `fcmpo` at `0x80065F60` / `bf cr0.lt` at `0x80065F64`).
///
/// The third member of the [`post_contact_effect_at_point_80065cc0`] / [`post_effect_and_sound_at_point_80065dc0`] family; only the
/// effect id, the variant word (`4` -> `6`) and the two sound tags differ.
///
/// # Original (untabled)
/// - Address: `0x80065EC0`, 244 B (ends at the `bclr` at `0x80065FB0`; 12 bytes
///   up to `0x80065FC0`)
/// - Table: slot 50 of `0x803084D0`, i.e. vtable offset `+0xD0`; also slot 50 of
///   `0x80325420` and `0x80326794`
/// - Reach: `vcall(actor, 0xD0)` with `r3 = this`, `r4 = point`, `f1 = scale`
/// - Wave-226 corpus size 244 B, matching the recursive-descent extent
/// - Not in `functions.tsv`; no Ghidra export
///
/// Frame: `stwu r1,-0x50(r1)`, `mflr`, saves `f31`, `r31`, `r30`; position at
/// `r1+0x28`, scale triple at `r1+0x10`, report at `r1+8`. The duplicate triple
/// at `r1+0x1C` is never read and is omitted.
///
/// # Arguments
/// - `this`: the player-class actor; `+0x38F` is the owner mask byte.
/// - `point`: readable `f32` pair.
/// - `scale`: the uniform effect scale and the `1.0` compare operand.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One effect post, one descriptor bind and one sound call.
///
/// # Safety
/// `this` readable at `+0x38F`, `point` readable for eight bytes, and the
/// effect/sound managers behind the three `r13` words live.
///
/// # Confidence
/// medium - all ids, the compare and the branch direction are literal; the
/// scale role is inferred from the sibling bodies.
/// Delegates to [`crate::game::worldmap::post_contact_effect_mode_six_80065ec0`], the canonical owner of this address.
pub unsafe fn post_contact_effect_mode_six_80065ec0(this: usize, point: usize, scale: f32) {
    // canonical: crate::game::worldmap::post_contact_effect_mode_six_80065ec0 owns this address.
    crate::game::worldmap::post_contact_effect_mode_six_80065ec0(this, point, scale);
}

// ---------------------------------------------------------------------------
// 0x80046DF0 - table slot 51 (vtable +0xD4): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// # Original (untabled)
/// - Address: `0x80046DF0`, 4 B (one `bclr`; 12 zero words up to `0x80046E00`)
/// - Table: slot 51 of `0x803084D0`, i.e. vtable offset `+0xD4`
/// - Reach: `vcall(actor, 0xD4)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::executeMain()`
pub unsafe fn da_pl_base_execute_main() {}

// ---------------------------------------------------------------------------
// 0x800588F0 - table slot 52 (vtable +0xD8): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// # Original (untabled)
/// - Address: `0x800588F0`, 4 B (one `bclr`; the preceding word at `0x800588EC`
///   is zero padding, the next body is `0x80058900`)
/// - Table: slot 52 of `0x803084D0`, i.e. vtable offset `+0xD8`
/// - Reach: `vcall(actor, 0xD8)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::executeLastPlayer()`
pub unsafe fn da_pl_base_execute_last_player() {}

// ---------------------------------------------------------------------------
// 0x800588E0 - table slot 53 (vtable +0xDC): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Sits four bytes below [`da_pl_base_execute_last_player`] in the same leaf run: `0x800588D0` is
/// `li r3,0; blr`, then `0x800588E0` and `0x800588F0` are each a bare `bclr`
/// followed by zero padding.
///
/// # Original (untabled)
/// - Address: `0x800588E0`, 4 B (one `bclr`; 12 zero bytes up to `0x800588F0`)
/// - Table: slot 53 of `0x803084D0`, i.e. vtable offset `+0xDC`
/// - Reach: `vcall(actor, 0xDC)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::executeLastAll()`
pub unsafe fn da_pl_base_execute_last_all() {}

// ---------------------------------------------------------------------------
// 0x80020BE0 - table slot 54 (vtable +0xE0): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0`.
///
/// # Original (untabled)
/// - Address: `0x80020BE0`, 8 B (`li r3,0`; `bclr` at `0x80020BE4`; 8 zero
///   bytes up to `0x80020BF0`)
/// - Table: slot 54 of `0x803084D0`, i.e. vtable offset `+0xE0`; also slot 54 of
///   `0x80326794`
/// - Reach: `vcall(actor, 0xE0)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::isItemKinopio()`
pub unsafe fn da_pl_base_is_item_kinopio() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x80056BC0 - table slot 55 (vtable +0xE4): store the argument at +0x1090
// ---------------------------------------------------------------------------

/// Stores the argument word at `this + 0x1090`.
///
/// The matching reader is `0x80056BD0`, which opens with
/// `lwz r0,0x1090(r3)`, so this is the setter of that word on the same class.
///
/// # Original (untabled)
/// - Address: `0x80056BC0`, 8 B (`stw r4,0x1090(r3)`; `bclr` at `0x80056BC4`;
///   8 zero bytes up to `0x80056BD0`, the reader)
/// - Table: slot 55 of `0x803084D0`, i.e. vtable offset `+0xE4`; also slot 55 of
///   `0x80326794`
/// - Reach: `vcall(actor, 0xE4)` with the value in `r4`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `this`: the actor.
/// - `value`: word written to `+0x1090`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `u32` store at `+0x1090`.
///
/// # Safety
/// `this + 0x1090` must be writable.
///
/// # Confidence
/// high - load/store and the offset are literal.
pub unsafe fn forward_80056bc0(this: usize, value: u32) {
    DaPlBase::at(this as usize).set_powerup(value);
}

// ---------------------------------------------------------------------------
// 0x80056D40 - table slot 56 (vtable +0xE8): constant 2 answer
// ---------------------------------------------------------------------------

/// Always answers `2`.
///
/// # Original (untabled)
/// - Address: `0x80056D40`, 8 B (`li r3,2`; `bclr` at `0x80056D44`; 8 zero
///   bytes up to `0x80056D50`)
/// - Table: slot 56 of `0x803084D0`, i.e. vtable offset `+0xE8`; also slot 56 of
///   `0x80326794`
/// - Reach: `vcall(actor, 0xE8)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `2`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::getTallType(signed char)`
pub unsafe fn da_pl_base_get_tall_type() -> u32 {
    2
}

// ===========================================================================
// Player-class vtable `0x803084C8`, method array `0x803084D0` (wave 240, lane E)
// ===========================================================================
//
// Continuation of wave 232 (slot 9 and 23-34) and wave 233 (39-56). Scanning
// forward from slot 56, the next twelve slots that still lack a translated
// `fn_<addr>` body anywhere in `src` are **57, 58, 59, 60, 63, 69, 70, 155,
// 156, 159, 161, 162**. Every other slot in the 57-162 range already has a
// real body: 61-62, 64-68, 71-154, 157-158 and 160 are defined in
// `game::worldmap` and `game::player` (for example slot 61 `0x800544E0`,
// slot 62 `0x80054F80`, the 76-84 and 85-154 recovery families, and slot 160
// `0x80051240`). A prose mention does not count: `0x80052870` appears twice in
// `game::worldmap` as the end boundary of the slot-130 body, but it has no
// definition there, so it is translated below.
//
// | slot | table word | vtable offset | target | extent | role |
// |---:|---|---:|---|---:|---|
// | 57 | `0x803085B4` | `+0xEC` | `0x80048080` | 8 | constant `0` answer |
// | 58 | `0x803085B8` | `+0xF0` | `0x80054EE0` | 8 | constant `0` answer |
// | 59 | `0x803085BC` | `+0xF4` | `0x80056BB0` | 8 | constant `0` answer |
// | 60 | `0x803085C0` | `+0xF8` | `0x80048090` | 8 | constant `0.0f` answer |
// | 63 | `0x803085CC` | `+0x104` | `0x800552C0` | 8 | constant `0.0f` answer |
// | 69 | `0x803085E4` | `+0x11C` | `0x80056360` | 8 | constant `0` answer |
// | 70 | `0x803085E8` | `+0x120` | `0x8004DCF0` | 8 | constant `0` answer |
// | 155 | `0x8030873C` | `+0x274` | `0x8004E280` | 8 | constant `0` answer |
// | 156 | `0x80308740` | `+0x278` | `0x80055EE0` | 4 | empty virtual hook |
// | 159 | `0x8030874C` | `+0x284` | `0x80051CF0` | 8 | constant `0` answer |
// | 161 | `0x80308754` | `+0x28C` | `0x80051A90` | 4 | empty virtual hook |
// | 162 | `0x80308758` | `+0x290` | `0x80052870` | 4 | empty virtual hook |
//
// The twelve bodies measure **84 B** prologue-to-`bclr`: seven 8-byte integer
// zeros, two 8-byte float zeros and three 4-byte empty hooks. None is a
// `functions.tsv` row, so none has a Ghidra export and none gets a
// `ledger/agents/` entry. No body has a branch, a stack frame or a call, so the
// recursive-descent extent is the return instruction plus the trailing
// alignment padding, which the walk stops at `bclr 20,0` (`0x4E800020`). The
// padding words between neighbours are zero and are never decoded.
//
// The two `f32` answers both load `0x8042B878` (`r2 - 0x7808`), the module's
// existing [`W87_ZERO_8042B878`] constant (`0.0f`), so they reuse it instead
// of declaring an `_E240` alias. The integer answers are the literal `li
// r3,0` (`0x38600000`). No new named constant is needed by this pass.
//
// One sharing fact: `0x80052870` (slot 162 here) is also slot 162 of the
// `WM_PLAYER_VTABLE` method array `0x8032679C`.

// ---------------------------------------------------------------------------
// 0x80048080 - table slot 57 (vtable +0xEC): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// Slot 57 opens a run of constant leaves at `0x80048080..0x800480C0`: this
/// body and slot 60 are two instructions each, and `0x800480A0`/`0x800480B0`/
/// `0x800480C0` are bare `bclr` hooks. `// inferred:` they are the class's
/// default zero/false and no-op responses for virtuals this subclass leaves
/// unimplemented.
///
/// # Original (untabled)
/// - Address: `0x80048080`, 8 B (`li r3,0`; `bclr` at `0x80048084`; eight zero
///   bytes up to `0x80048090`, slot 60)
/// - Table: slot 57 of `0x803084D0`, i.e. vtable offset `+0xEC`
/// - Reach: `vcall(actor, 0xEC)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal (`0x38600000`, `0x4E800020`).
///
/// Symbol: `daPlBase_c::getHeadBgPointData()`
pub unsafe fn da_pl_base_get_head_bg_point_data() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x80054EE0 - table slot 58 (vtable +0xF0): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// Sits immediately before the real body `0x80054EF0`, which indexes the
/// `+0x250` sub-object array with the incoming argument and derives a
/// two-component delta from its `+0xA0..+0xAC` fields; slot 58 is the zero leaf
/// of that neighbour pair.
///
/// # Original (untabled)
/// - Address: `0x80054EE0`, 8 B (`li r3,0`; `bclr` at `0x80054EE4`; eight zero
///   bytes up to `0x80054EF0`)
/// - Table: slot 58 of `0x803084D0`, i.e. vtable offset `+0xF0`
/// - Reach: `vcall(actor, 0xF0)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::getWallBgPointData()`
pub unsafe fn da_pl_base_get_wall_bg_point_data() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x80056BB0 - table slot 59 (vtable +0xF4): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// The next body `0x80056BC0` is this module's [`forward_80056bc0`] (slot 55, the
/// `+0x1090` setter), so slot 59 is the usual zero leaf inserted before a
/// shared setter implementation.
///
/// # Original (untabled)
/// - Address: `0x80056BB0`, 8 B (`li r3,0`; `bclr` at `0x80056BB4`; eight zero
///   bytes up to `0x80056BC0`)
/// - Table: slot 59 of `0x803084D0`, i.e. vtable offset `+0xF4`
/// - Reach: `vcall(actor, 0xF4)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::getFootBgPointData()`
pub unsafe fn da_pl_base_get_foot_bg_point_data() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x80048090 - table slot 60 (vtable +0xF8): constant 0.0f answer
// ---------------------------------------------------------------------------

/// Always answers `0.0f` (`lfs f1, 0x8042B878`).
///
/// The returned word is the module's [`W87_ZERO_8042B878`] (`r2 - 0x7808`),
/// so this is the float counterpart of the neighbouring zero leaves. The body
/// is followed by four bare `bclr` hooks at `0x800480A0..0x800480C0`.
///
/// # Original (untabled)
/// - Address: `0x80048090`, 8 B (`lfs f1,-30728(r2)`; `bclr` at `0x80048094`;
///   eight zero bytes up to `0x800480A0`)
/// - Table: slot 60 of `0x803084D0`, i.e. vtable offset `+0xF8`
/// - Reach: `vcall(actor, 0xF8)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0.0f`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the load is from the fixed `r2` small-data area.
///
/// # Confidence
/// high - the load target `0x8042B878` reads `0x00000000`, i.e. `0.0f`.
///
/// Symbol: `daPlBase_c::getStandHeadBgPointY()`
pub unsafe fn da_pl_base_get_stand_head_bg_point_y() -> f32 {
    W87_ZERO_8042B878
}

// ---------------------------------------------------------------------------
// 0x800552C0 - table slot 63 (vtable +0x104): constant 0.0f answer
// ---------------------------------------------------------------------------

/// Always answers `0.0f` (`lfs f1, 0x8042B878`).
///
/// Same two-instruction float leaf as slot 60. The next body `0x800552D0`
/// raises the `+0xEC` value by a `+0xB0` term and republishes it, so slot 63
/// is a separate zero leaf in the same dispatch neighbourhood, not a shared
/// body.
///
/// # Original (untabled)
/// - Address: `0x800552C0`, 8 B (`lfs f1,-30728(r2)`; `bclr` at `0x800552C4`;
///   eight zero bytes up to `0x800552D0`)
/// - Table: slot 63 of `0x803084D0`, i.e. vtable offset `+0x104`
/// - Reach: `vcall(actor, 0x104)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0.0f`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the load is from the fixed `r2` small-data area.
///
/// # Confidence
/// high - the load target is the same `0x8042B878` zero word as slot 60.
///
/// Symbol: `daPlBase_c::getSandSinkRate()`
pub unsafe fn da_pl_base_get_sand_sink_rate() -> f32 {
    W87_ZERO_8042B878
}

// ---------------------------------------------------------------------------
// 0x80056360 - table slot 69 (vtable +0x11C): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// The next body `0x80056370` maintains the `+0x3B0` bitmask and the
/// `+0x3B8 + 4*i` word array, so this is the zero leaf that precedes that
/// indexed setter.
///
/// # Original (untabled)
/// - Address: `0x80056360`, 8 B (`li r3,0`; `bclr` at `0x80056364`; eight zero
///   bytes up to `0x80056370`)
/// - Table: slot 69 of `0x803084D0`, i.e. vtable offset `+0x11C`
/// - Reach: `vcall(actor, 0x11C)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::setBalloonInDispOut(int)`
pub unsafe fn da_pl_base_set_balloon_in_disp_out() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x8004DCF0 - table slot 70 (vtable +0x120): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// The next body `0x8004DD00` probes `0x8004DB40(this, 1/2/3)` and answers
/// `1` when any probe succeeds; slot 70 is the zero leaf immediately before
/// that three-probe predicate.
///
/// # Original (untabled)
/// - Address: `0x8004DCF0`, 8 B (`li r3,0`; `bclr` at `0x8004DCF4`; eight zero
///   bytes up to `0x8004DD00`)
/// - Table: slot 70 of `0x803084D0`, i.e. vtable offset `+0x120`
/// - Reach: `vcall(actor, 0x120)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::isChange()`
pub unsafe fn da_pl_base_is_change() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x8004E280 - table slot 155 (vtable +0x274): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// Slot 155 is the first slot of the 0x270s block. The next body
/// `0x8004E290` is a three-argument method that queries two virtuals and then
/// tail-calls into the `+0x1418` sub-object; this leaf is its zero sibling.
///
/// # Original (untabled)
/// - Address: `0x8004E280`, 8 B (`li r3,0`; `bclr` at `0x8004E284`; eight zero
///   bytes up to `0x8004E290`)
/// - Table: slot 155 of `0x803084D0`, i.e. vtable offset `+0x274`
/// - Reach: `vcall(actor, 0x274)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::setTimeOverDemo()`
pub unsafe fn da_pl_base_set_time_over_demo() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x80055EE0 - table slot 156 (vtable +0x278): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Sits directly above `0x80055EF0`, a body that forwards three request ids to
/// `0x80056CB0` and one to `0x80056CF0`. Slot 156 itself reads no argument and
/// touches no memory.
///
/// # Original (untabled)
/// - Address: `0x80055EE0`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80055EF0`)
/// - Table: slot 156 of `0x803084D0`, i.e. vtable offset `+0x278`
/// - Reach: `vcall(actor, 0x278)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::setFallDownDemo()`
pub unsafe fn da_pl_base_set_fall_down_demo() {}

// ---------------------------------------------------------------------------
// 0x80051CF0 - table slot 159 (vtable +0x284): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// The next body `0x80051D00` selects one of four animation ids from the
/// `0x80315B90 + 8` mode word and the incoming flag before issuing the
/// `+0x434` virtual; slot 159 is the zero leaf before that selector.
///
/// # Original (untabled)
/// - Address: `0x80051CF0`, 8 B (`li r3,0`; `bclr` at `0x80051CF4`; eight zero
///   bytes up to `0x80051D00`)
/// - Table: slot 159 of `0x803084D0`, i.e. vtable offset `+0x284`
/// - Reach: `vcall(actor, 0x284)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::updateDemoKimePose(daPlBase_c::ClearType_e)`
pub unsafe fn da_pl_base_update_demo_kime_pose() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x80051A90 - table slot 161 (vtable +0x28C): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Sits directly above `0x80051AA0`, which stores its two arguments at
/// `+0x1458` and `+0x3F4`; slot 161 is the untouched default for that pair.
///
/// # Original (untabled)
/// - Address: `0x80051A90`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80051AA0`)
/// - Table: slot 161 of `0x803084D0`, i.e. vtable offset `+0x28C`
/// - Reach: `vcall(actor, 0x28C)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::executeDemoGoal_Run()`
pub unsafe fn da_pl_base_execute_demo_goal_run() {}

// ---------------------------------------------------------------------------
// 0x80052870 - table slot 162 (vtable +0x290): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// The next body `0x80052880` forwards four request ids to `0x80056CB0` and,
/// when the `+0x3F4` byte is `4`, a fifth; this slot is the no-op default
/// immediately before it. The same word `0x80052870` is slot 162 of the
/// `WM_PLAYER_VTABLE` method array `0x8032679C`, so the two classes share the
/// empty implementation.
///
/// # Original (untabled)
/// - Address: `0x80052870`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80052880`)
/// - Table: slot 162 of `0x803084D0`, i.e. vtable offset `+0x290`; also slot
///   162 of `0x8032679C`
/// - Reach: `vcall(actor, 0x290)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::initializeDemoControl()`
pub unsafe fn da_pl_base_initialize_demo_control() {}

// ===========================================================================
// Player-class vtable `0x803084C8`, method array `0x803084D0` (wave 241, lane E)
// ===========================================================================
//
// Continuation of wave 240 (slots 57-60, 63, 69, 70, 155, 156, 159, 161, 162).
// Scanning forward from slot 163, the next twelve slots that still lack a
// translated `fn_<addr>` body anywhere in `src` are **167, 173, 174, 175, 179,
// 180, 181, 182, 183, 184, 186, 188**. Slots 163-166 (`0x80047390`,
// `0x800475B0`, `0x800475D0`, `0x800475C0`), 168-172, 176-178, 185
// (`0x800480D0`) and 187 (`0x80048170`) already have bodies in `game::player`
// or, for the three `0x800475xx` leaves, `game::worldmap`. A prose mention does
// not count: `0x800480A0`/`0x800480B0`/`0x800480C0` are named in the docs of
// slots 57-60 only and are translated below.
//
// | slot | table word | vtable offset | target | extent | role |
// |---:|---|---:|---|---:|---|
// | 167 | `0x8030876C` | `+0x2A4` | `0x80047790` | 4 | empty virtual hook |
// | 173 | `0x80308784` | `+0x2BC` | `0x80047BE0` | 4 | empty virtual hook |
// | 174 | `0x80308788` | `+0x2C0` | `0x80047C00` | 4 | empty virtual hook |
// | 175 | `0x8030878C` | `+0x2C4` | `0x80047BF0` | 4 | empty virtual hook |
// | 179 | `0x8030879C` | `+0x2D4` | `0x80047D80` | 4 | empty virtual hook |
// | 180 | `0x803087A0` | `+0x2D8` | `0x80047DA0` | 4 | empty virtual hook |
// | 181 | `0x803087A4` | `+0x2DC` | `0x80047D90` | 4 | empty virtual hook |
// | 182 | `0x803087A8` | `+0x2E0` | `0x800480A0` | 4 | empty virtual hook |
// | 183 | `0x803087AC` | `+0x2E4` | `0x800480C0` | 4 | empty virtual hook |
// | 184 | `0x803087B0` | `+0x2E8` | `0x800480B0` | 4 | empty virtual hook |
// | 186 | `0x803087B8` | `+0x2F0` | `0x800481C0` | 560 | motion refresh + pose dispatch |
// | 188 | `0x803087C0` | `+0x2F8` | `0x80048C00` | 4 | empty virtual hook |
//
// The twelve bodies measure **596 B** prologue-to-`bclr`: eleven 4-byte empty
// hooks plus the 560-byte `0x800481C0`. None is a `functions.tsv` row, so none
// has a Ghidra export and none gets a `ledger/agents/` entry. The empty hooks
// are one `bclr 20,0` (`0x4E800020`) followed by twelve zero padding bytes;
// the padding words between neighbours are never decoded. The `0x800481C0`
// extent is its prologue at `0x800481C0` through the epilogue `bclr` at
// `0x800483EC`, i.e. up to the helper `0x800483F0`.
//
// Slots 183 and 184 are deliberately swapped in the table: slot 183 names
// `0x800480C0` and slot 184 names `0x800480B0`. The bodies are identical
// `bclr` words, so the reconstruction keeps the vtable order instead of
// assuming a monotonic target run.
//
// No new animation-name constant is needed: the two strings the dispatch
// starts, `0x8035431C` and `0x8035439C`, already exist as
// [`IFACE_NAME_8035431C`] and [`W22_ANIM_NAME_8035439C`] and are already used
// with actor slot `+0x294`.

/// `0.3f` at `0x8042B898` (`r2 - 0x77E8`) - multiplier that turns the
/// animation height into the target angle of [`da_pl_base_execute_state_slip`].
pub(crate) const E241_ANGLE_SCALE_03: f32 = 0.3;

/// `0x8015F200` - `crate::game::task::step_angle_toward`, called with the
/// five-argument shape `(value, target, divisor, max step, snap)`.
pub(crate) const E241_ANGLE_APPROACH_8015F200: usize = 0x8015_F200;

// ---------------------------------------------------------------------------
// 0x80047790 - table slot 167 (vtable +0x2A4): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// The next body `0x800477A0` clears event flag `0x52` unconditionally and
/// `0x800477B0` repeats that behind a test; slot 167 is the no-op default
/// immediately before the flag-clearing pair.
///
/// # Original (untabled)
/// - Address: `0x80047790`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x800477A0`)
/// - Table: slot 167 of `0x803084D0`, i.e. vtable offset `+0x2A4`
/// - Reach: `vcall(actor, 0x2A4)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::initializeState_Walk()`
pub unsafe fn da_pl_base_initialize_state_walk() {}

// ---------------------------------------------------------------------------
// 0x80047BE0 - table slot 173 (vtable +0x2BC): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Slot 173 opens the `0x80047BE0..0x80047C00` run of three empty defaults.
/// The first real body after it, `0x80047C10` (slot 230), tests bit 0 of
/// `+0x10D4` and, when the bit is clear, plays `0x8035431C` through actor slot
/// `+0x294`.
///
/// # Original (untabled)
/// - Address: `0x80047BE0`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80047BF0`)
/// - Table: slot 173 of `0x803084D0`, i.e. vtable offset `+0x2BC`
/// - Reach: `vcall(actor, 0x2BC)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::initializeState_SitJump()`
pub unsafe fn da_pl_base_initialize_state_sit_jump() {}

// ---------------------------------------------------------------------------
// 0x80047BF0 - table slot 175 (vtable +0x2C4): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Middle member of the `0x80047BE0..0x80047C00` empty run; the table lists it
/// after `0x80047C00` even though its body sits at the lower address.
///
/// # Original (untabled)
/// - Address: `0x80047BF0`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80047C00`)
/// - Table: slot 175 of `0x803084D0`, i.e. vtable offset `+0x2C4`
/// - Reach: `vcall(actor, 0x2C4)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::finalizeState_SitJump()`
pub unsafe fn da_pl_base_finalize_state_sit_jump() {}

// ---------------------------------------------------------------------------
// 0x80047C00 - table slot 174 (vtable +0x2C0): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Last of the three empty defaults before `0x80047C10`, the slot-230 body
/// that plays `0x8035431C` when ground bit 0 of `+0x10D4` is clear.
///
/// # Original (untabled)
/// - Address: `0x80047C00`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80047C10`)
/// - Table: slot 174 of `0x803084D0`, i.e. vtable offset `+0x2C0`
/// - Reach: `vcall(actor, 0x2C0)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::executeState_SitJump()`
pub unsafe fn da_pl_base_execute_state_sit_jump() {}

// ---------------------------------------------------------------------------
// 0x80047D80 - table slot 179 (vtable +0x2D4): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Opens the `0x80047D80..0x80047DA0` run of three empty defaults. They are
/// followed by `0x80047DB0` (a `li r3,0` answer) and `0x80047DC0`, the
/// brake/idle animation-rate selector.
///
/// # Original (untabled)
/// - Address: `0x80047D80`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80047D90`)
/// - Table: slot 179 of `0x803084D0`, i.e. vtable offset `+0x2D4`
/// - Reach: `vcall(actor, 0x2D4)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::initializeState_Land()`
pub unsafe fn da_pl_base_initialize_state_land() {}

// ---------------------------------------------------------------------------
// 0x80047DA0 - table slot 180 (vtable +0x2D8): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// The table pairs this slot with the highest address of its empty run;
/// slot 181 names the body at the lower address `0x80047D90`.
///
/// # Original (untabled)
/// - Address: `0x80047DA0`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80047DB0`)
/// - Table: slot 180 of `0x803084D0`, i.e. vtable offset `+0x2D8`
/// - Reach: `vcall(actor, 0x2D8)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::executeState_Land()`
pub unsafe fn da_pl_base_execute_state_land() {}

// ---------------------------------------------------------------------------
// 0x80047D90 - table slot 181 (vtable +0x2DC): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Address order is `0x80047D80`, `0x80047D90`, `0x80047DA0`, while table
/// order is slots 179, 181, 180; all three are the same `bclr` word.
///
/// # Original (untabled)
/// - Address: `0x80047D90`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80047DA0`)
/// - Table: slot 181 of `0x803084D0`, i.e. vtable offset `+0x2DC`
/// - Reach: `vcall(actor, 0x2DC)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::finalizeState_Land()`
pub unsafe fn da_pl_base_finalize_state_land() {}

// ---------------------------------------------------------------------------
// 0x800480A0 - table slot 182 (vtable +0x2E0): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// First of the three empty defaults at `0x800480A0..0x800480C0`, named in
/// the docs of slots 57 and 60 but never defined until now. The run is
/// followed by slot 185, `0x800480D0`, the `0x16` attack-effect handler.
///
/// # Original (untabled)
/// - Address: `0x800480A0`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x800480B0`)
/// - Table: slot 182 of `0x803084D0`, i.e. vtable offset `+0x2E0`
/// - Reach: `vcall(actor, 0x2E0)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::initializeState_Crouch()`
pub unsafe fn da_pl_base_initialize_state_crouch() {}

// ---------------------------------------------------------------------------
// 0x800480C0 - table slot 183 (vtable +0x2E4): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Highest address of the empty run but the middle slot, because slots 183 and
/// 184 are swapped relative to the address order.
///
/// # Original (untabled)
/// - Address: `0x800480C0`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x800480D0`)
/// - Table: slot 183 of `0x803084D0`, i.e. vtable offset `+0x2E4`
/// - Reach: `vcall(actor, 0x2E4)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::executeState_Crouch()`
pub unsafe fn da_pl_base_execute_state_crouch() {}

// ---------------------------------------------------------------------------
// 0x800480B0 - table slot 184 (vtable +0x2E8): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Last slot of the empty run; the next table word names the `0x16`
/// attack-effect handler `0x800480D0`.
///
/// # Original (untabled)
/// - Address: `0x800480B0`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x800480C0`)
/// - Table: slot 184 of `0x803084D0`, i.e. vtable offset `+0x2E8`
/// - Reach: `vcall(actor, 0x2E8)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::finalizeState_Crouch()`
pub unsafe fn da_pl_base_finalize_state_crouch() {}

// ---------------------------------------------------------------------------
// 0x800481C0 - table slot 186 (vtable +0x2F0): motion refresh + pose dispatch
// ---------------------------------------------------------------------------

/// Refreshes the player's motion state, eases the `+0x100` angle, and
/// dispatches the `+0x14A4` attack pose.
///
/// The prologue runs five motion steps in the original order: the speed-source
/// selector [`da_pl_base_gravity_set`], actor slot `+0x44C`, the horizontal-speed
/// dispatcher [`da_pl_base_move_speed_set`], the speed-table dispatcher [`da_pl_base_power_set`], and
/// the one-byte countdown [`crate::runtime::cpp::s_lib_calc_timer`] at `+0x490`.
///
/// When bit 0 of `+0x10D4` (the ground-state flag used by [`da_pl_base_gravity_set`]) is
/// set, the animation controller at `+0x1EC` is queried for its height with
/// [`crate::game::stage::d_bc_get_saka_angle`] and the `+0x348` direction byte as the "invert" argument.
/// The signed height is truncated to `i16`, converted to `f32` with the
/// CodeWarrior `2^52` magic, multiplied by `0.3f` (`0x8042B898`), and truncated
/// again to form the target. `0x8015F200` then eases the halfword at `+0x100`
/// toward it with divisor `4`, a `0x2000` maximum step and a `0x100` snap
/// window. With bit 0 clear the target is `0`.
///
/// The answer of actor slot `+0x448` is kept across the pose dispatch. If bit 3
/// of `+0x10D8` is set, the countdown byte at `+0x490` is forced to `9` and the
/// dispatch runs at once. Otherwise [`da_pl_base_check_jump_trigger`] can abort the frame, and a
/// non-zero slot-`+0x448` answer combined with a zero countdown byte and a
/// non-zero [`da_pl_base_check_slip_end_key`] ("busy movement") answer runs the turn handler
/// [`da_pl_base_change_action_slip_end`] with `0` and returns.
///
/// The pose word `+0x14A4` then selects:
/// * `0`: with ground bit 0 set, actor slot `+0x39C` receives the `+0x448`
///   answer; with the bit clear the movement-state predicates
///   [`d_ac_py_key_trigger_jump`] and [`d_ac_py_key_trigger_cross`] choose between the `0x8035431C`
///   animation on slot `+0x294` and the same slot-`+0x39C` call.
/// * `1`: zeroes `+0x110` and, when the interface record at
///   `[[player+0xDE8]+4]+0x28` reports its bound
///   ([`crate::resource::registry::m3d_fanm_is_stop`]), plays the `0x8035439C`
///   animation with argument `1`.
/// * `2`: the same interface test, then [`da_pl_base_change_action_slip_end`] with `1`.
/// * any other value: returns.
///
/// # Original (untabled)
/// - Address: `0x800481C0`, 560 B (prologue `0x800481C0`; epilogue `bclr` at
///   `0x800483EC`; next body `0x800483F0`)
/// - Table: slot 186 of `0x803084D0`, i.e. vtable offset `+0x2F0`
/// - Reach: `vcall(actor, 0x2F0)`
/// - Not in `functions.tsv`; no Ghidra export
/// - Evidence: `work/dol/main.elf` raw image (disassembly in
///   `work/wave241/laneE_disasm_big.txt`)
///
/// # Arguments
/// - `player`: gameplay player actor. Reads `+0x60` (vtable), `+0x100`
///   (steered halfword), `+0x10D4`/`+0x10D8` (state flags), `+0x14A4` (attack
///   pose), `+0x1EC` (animation controller), `+0x348` (direction byte),
///   `+0x490` (countdown byte), `+0xDE8` (movement interface) and `+0xEA4`
///   (movement-state record).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls at least seven routines and up to five actor/interface virtuals; may
/// write `+0x100` (through `0x8015F200`), `+0x110` (pose 1), `+0x490` (countdown
/// byte), and through the callees the speed fields `+0x10C`/`+0x110`/`+0x114`.
///
/// # Safety
/// `player` must be a live player actor; `+0x60` must hold a vtable whose
/// `+0x294`, `+0x39C`, `+0x448` and `+0x44C` entries accept the argument
/// shapes used here, and the interface object at `[[player+0xDE8]+4]` must be
/// live.
///
/// # Confidence
/// high - every load, store, call argument and branch target was read from the
/// raw words; the gameplay names of `0x8035431C`/`0x8035439C` and of the
/// `+0x14A4` poses are inferred from the neighbouring handlers.
///
/// Symbol: `daPlBase_c::executeState_Slip()`
pub unsafe fn da_pl_base_execute_state_slip(player: usize) {
    // Each Rust callee with a stack frame runs in its own original frame
    // (`platform::in_frame`), so stack addresses its guest calls leave behind
    // match the original's: 0x80057AD0 -> 0x800579C0 stores the address of a
    // block at its own `r1+8` in +0x14A0. The leaves 0x8004C450, 0x800483F0,
    // 0x800708C0 and 0x8005E4E0 have no frame and need no wrap.
    platform::in_frame(0x8004_C480, || da_pl_base_gravity_set(player));
    call_actor_slot1(player, 0x44C);
    platform::in_frame(0x8004_B730, || da_pl_base_move_speed_set(player));
    da_pl_base_power_set(player);
    // observed 0x80048200..0x80048204: decrement the byte at +0x490.
    crate::runtime::cpp::s_lib_calc_timer(player + 0x490);

    // observed 0x80048208..0x80048268: ground bit 0 selects a target angle
    // derived from the animation height; otherwise the target is 0.
    let target = if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1) != 0 {
        let direction = DActor::at(player as usize).facing() as u32;
        let height = crate::game::stage::d_bc_get_saka_angle(player + ACTOR_ANIM, direction) as i16;
        // observed: `2^52` magic int->float, `fmuls` by 0.3f, `fctiwz`.
        (height as f32 * E241_ANGLE_SCALE_03) as i32
    } else {
        0
    };
    platform::call5(
        E241_ANGLE_APPROACH_8015F200,
        (player + 0x100) as u32,
        (target as i16) as i32 as u32,
        4,
        0x2000,
        0x100,
    );

    let value = call_actor_slot1(player, 0x448);

    // observed 0x80048284..0x800482E0: forced countdown, abort, or turn.
    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d8() & 8) != 0 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_490(9);
    } else {
        if platform::in_frame(0x8005_7AD0, || da_pl_base_check_jump_trigger(player)) != 0 {
            return;
        }
        if value != 0
            && (crate::game::layouts::DaPlBase::at(player as usize).unk_490() as i8) == 0
            && platform::in_frame(0x8004_B380, || da_pl_base_check_slip_end_key(player)) != 0
        {
            platform::in_frame(0x8004_88F0, || da_pl_base_change_action_slip_end(player, 0));
            return;
        }
    }

    match crate::game::layouts::DaPlBase::at(player as usize).unk_14a4() {
        // observed 0x80048304..0x8004836C
        0 => {
            if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1) != 0 {
                call_actor_slot(player, 0x39C, value);
            } else if platform::in_frame(0x8005_E6F0, || d_ac_py_key_trigger_jump(player + ACTOR_MOVE_STATE))
                || d_ac_py_key_trigger_cross(player + ACTOR_MOVE_STATE) != 0
            {
                call_actor_slot3(player, 0x294, IFACE_NAME_8035431C, 0);
            } else {
                call_actor_slot(player, 0x39C, value);
            }
        }
        // observed 0x80048370..0x800483B0
        1 => {
            DBaseActor::at(player as usize).set_forward_speed_target(ACTOR_ZERO);
            let interface =
                crate::game::layouts::DPyMdlMng::at(crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize).model()
                    as usize;
            if platform::in_frame(0x8016_9020, || crate::resource::registry::m3d_fanm_is_stop(interface + 0x28)) {
                call_actor_slot3(player, 0x294, W22_ANIM_NAME_8035439C as u32, 1);
            }
        }
        // observed 0x800483B4..0x800483D4
        2 => {
            let interface =
                crate::game::layouts::DPyMdlMng::at(crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize).model()
                    as usize;
            if platform::in_frame(0x8016_9020, || crate::resource::registry::m3d_fanm_is_stop(interface + 0x28)) {
                platform::in_frame(0x8004_88F0, || da_pl_base_change_action_slip_end(player, 1));
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 0x80048C00 - table slot 188 (vtable +0x2F8): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// The next bodies are the two empty leaves `0x80048C10` (slot 190) and
/// `0x80048C20` (slot 189), then `0x80048C30` (a `li r3,0` answer) and
/// [`da_pl_base_set_vs_pl_hip_attack_effect`], the `Wm_mr_misshit` effect spawner.
///
/// # Original (untabled)
/// - Address: `0x80048C00`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80048C10`)
/// - Table: slot 188 of `0x803084D0`, i.e. vtable offset `+0x2F8`
/// - Reach: `vcall(actor, 0x2F8)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::initializeState_Turn()`
pub unsafe fn da_pl_base_initialize_state_turn() {}

// ===========================================================================
// Player-class vtable `0x803084C8`, method array `0x803084D0` (wave 242, lane E)
// ===========================================================================
//
// Continuation from slot 188 (wave 241 lane E). Walking the method array forward
// from slot 189, the next twelve slots that still lack a translated
// `fn_<addr>` body anywhere in `src` are **189, 190, 194, 195, 196, 198, 199,
// 200, 201, 202, 204, 206**. Slots 191-193 (`0x800497E0`, `0x80049940`,
// `0x80049880`), 197 (`0x80049AB0`), 203 (`0x8004A400`) and 205 (`0x8004A4D0`)
// already have bodies in `game::player`. Slots 207 (`0x8004A690`) and 208
// (`0x8004A680`) are still uncovered empty leaves beyond this window.
//
// | slot | table word | vtable offset | target | extent | role |
// |---:|---|---:|---|---:|---|
// | 189 | `0x803087C4` | `+0x2FC` | `0x80048C20` | 4 B | empty leaf |
// | 190 | `0x803087C8` | `+0x300` | `0x80048C10` | 4 B | empty leaf |
// | 194 | `0x803087D8` | `+0x310` | `0x80049A10` | 4 B | empty leaf |
// | 195 | `0x803087DC` | `+0x314` | `0x80049A30` | 4 B | empty leaf |
// | 196 | `0x803087E0` | `+0x318` | `0x80049A20` | 4 B | empty leaf |
// | 198 | `0x803087E8` | `+0x320` | `0x80049BB0` | 180 B | flag-`0x86` pose refresh |
// | 199 | `0x803087EC` | `+0x324` | `0x80049B60` | 72 B | clear flags 0x14/0x15 |
// | 200 | `0x803087F0` | `+0x328` | `0x80049E10` | 308 B | hit recoil from linked object |
// | 201 | `0x803087F4` | `+0x32C` | `0x80049FA0` | 620 B | pose follow-up / effect strength |
// | 202 | `0x803087F8` | `+0x330` | `0x80049F50` | 68 B | clear flags 0x16/0x14 |
// | 204 | `0x80308800` | `+0x338` | `0x8004A510` | 352 B | `Wm_mr_sprisesmoke` + speed |
// | 206 | `0x80308808` | `+0x340` | `0x8004A670` | 4 B | empty leaf |
//
// Total **1624 B**: six bare `bclr` hooks (24 B) and six real bodies (1600 B).
//
// Table order is not address order. Slot 195 names `0x80049A30` while slot 196
// names `0x80049A20`; slot 198 names `0x80049BB0` while slot 199 names
// `0x80049B60`. The reconstruction follows the method-array order, so the
// functions below appear 189, 190, 194, 195, 196, 198, 199, 200, 201, 202, 204,
// 206 even though the addresses are not monotonic.
//
// None of the twelve is a `functions.tsv` row: no Ghidra export, no
// `ledger/agents/` entry, and every body carries `# Original (untabled)`.
// Extents run from the prologue to the `bclr` word; the zero words between
// neighbours are alignment padding and are never decoded.
//
// Shared code: `0x8035431C` is [`IFACE_NAME_8035431C`], `0x8042B8D0` is
// [`W22_TENTH`], `0x8042B840` is [`W18_DIRECTION_TABLE_8042B840`], `0x8042B8E4`
// is [`W91_HIT_STRENGTH_AIR_8042B8E4`], `0x8042A008` is
// [`OWNER_TABLE_8042A008`] (loaded, not addressed) and `[[player+0xDE8]+4]` is
// the effect interface used by the sibling bodies. Only five `_E242` constants
// are new.

// ---------------------------------------------------------------------------
// Wave-242 lane-E constants
// ---------------------------------------------------------------------------

/// `0.35f` at `0x8042B8F8` (`r2 - 0x7788`): the speed target written by
/// [`da_pl_base_execute_state_funsui`] and the `abs(+0x10C)` threshold that selects its `+0x11C`
/// animation rate.
pub(crate) const E242_SPEED_TARGET_035: f32 = f32::from_bits(0x3EB3_3333);

/// `0.04f` at `0x8042B8FC` (`r2 - 0x7784`): the low `+0x11C` animation rate
/// written by [`da_pl_base_execute_state_funsui`] when `abs(+0x10C)` is at most `0.35`.
pub(crate) const E242_ANIM_RATE_LOW_004: f32 = f32::from_bits(0x3D23_D70A);

/// `3.828f` at `0x8042B8E8` (`r2 - 0x7798`): the second `+0x3FC` effect
/// strength in [`da_pl_base_execute_state_player_jump_dai`].
pub(crate) const E242_EFFECT_STRENGTH_8042B8E8: f32 = f32::from_bits(0x4074_FDF4);

/// `4.628f` at `0x8042B8EC` (`r2 - 0x7794`): the third `+0x3FC` effect
/// strength in [`da_pl_base_execute_state_player_jump_dai`].
pub(crate) const E242_EFFECT_STRENGTH_8042B8EC: f32 = f32::from_bits(0x4094_1894);

/// `4.428f` at `0x8042B8F0` (`r2 - 0x7790`): the pose-1 `+0x3FC` effect
/// strength in [`da_pl_base_execute_state_player_jump_dai`].
pub(crate) const E242_EFFECT_STRENGTH_8042B8F0: f32 = f32::from_bits(0x408D_B22D);

// ---------------------------------------------------------------------------
// Wave-242 lane-E helpers
// ---------------------------------------------------------------------------

/// Calls `vtable[slot]` on an arbitrary actor with only the receiver.
///
/// [`da_pl_base_initialize_state_player_jump_dai`] and [`da_pl_base_execute_state_player_jump_dai`] dispatch on the actor returned by
/// `0x80162D00`, not on the player, so [`call_actor_slot1`] cannot be reused.
///
/// # Safety
/// `object + 0x60` must hold a live vtable and `slot` must name a one-argument
/// method.
pub(crate) unsafe fn e242_call_object_slot1(object: usize, slot: usize) -> u32 {
    let vtable = platform::read_u32(object + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
    let method = platform::read_u32(vtable + slot) as usize;
    platform::call1(method, object as u32)
}

/// Calls `vtable[slot]` on an arbitrary actor with two integer arguments.
///
/// # Safety
/// `object + 0x60` must hold a live vtable and `slot` must name a
/// three-argument method.
pub(crate) unsafe fn e242_call_object_slot3(object: usize, slot: usize, a: u32, b: u32) -> u32 {
    let vtable = platform::read_u32(object + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
    let method = platform::read_u32(vtable + slot) as usize;
    platform::call3(method, object as u32, a, b)
}

/// Calls the player's `+0x3FC` effect slot with two floats and the
/// `(player, 1, flag, extra)` tail.
///
/// Same six-register shape as [`w91_call_effect_3fc`], which fixes the last
/// integer to `0`; [`da_pl_base_execute_state_player_jump_dai`] also passes `2`, so this variant keeps both
/// tail integers. The floats travel in `f1`/`f2` and the receiver plus three
/// integers in `r3..r6`.
///
/// # Safety
/// `player + 0x60` must hold a vtable whose `+0x3FC` entry accepts this exact
/// six-argument shape.
pub(crate) unsafe fn e242_call_effect_3fc(
    player: usize,
    a: f32,
    b: f32,
    flag: u32,
    extra: u32,
) -> u32 {
    let vtable = platform::read_u32(player + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
    let method = ActUnkE242CallEffect3fcVtableView::at(vtable).unk_3fc() as usize;
    let function = crate::platform::guest_fn!(method, fn(f32, f32, u32, u32, u32, u32) -> u32);
    function(a, b, player as u32, 1, flag, extra)
}

// ---------------------------------------------------------------------------
// 0x80048C20 - table slot 189 (vtable +0x2FC): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// The address-order neighbour is slot 190's `0x80048C10`; the next body is the
/// `li r3,0` leaf `0x80048C30`. The method array names slot 189 before slot 190,
/// so this hook is documented first.
///
/// # Original (untabled)
/// - Address: `0x80048C20`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80048C30`)
/// - Table: slot 189 of `0x803084D0`, i.e. vtable offset `+0x2FC`
/// - Reach: `vcall(actor, 0x2FC)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::executeState_Turn()`
pub unsafe fn da_pl_base_execute_state_turn() {}

// ---------------------------------------------------------------------------
// 0x80048C10 - table slot 190 (vtable +0x300): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Sits between the empty slot-188 hook [`da_pl_base_initialize_state_turn`] and slot 189's
/// `0x80048C20`. The three-word gap after this body is padding.
///
/// # Original (untabled)
/// - Address: `0x80048C10`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80048C20`)
/// - Table: slot 190 of `0x803084D0`, i.e. vtable offset `+0x300`
/// - Reach: `vcall(actor, 0x300)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::finalizeState_Turn()`
pub unsafe fn da_pl_base_finalize_state_turn() {}

// ---------------------------------------------------------------------------
// 0x80049A10 - table slot 194 (vtable +0x310): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Follows the real body `0x80049940` (slot 192) and precedes the empty
/// `0x80049A20` (slot 196). The three zero words up to `0x80049A20` are padding.
///
/// # Original (untabled)
/// - Address: `0x80049A10`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80049A20`)
/// - Table: slot 194 of `0x803084D0`, i.e. vtable offset `+0x310`
/// - Reach: `vcall(actor, 0x310)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::initializeState_Swim()`
pub unsafe fn da_pl_base_initialize_state_swim() {}

// ---------------------------------------------------------------------------
// 0x80049A30 - table slot 195 (vtable +0x314): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// The method array names this slot before slot 196's `0x80049A20`, i.e. the
/// table order is `...A10, A30, A20...`. The next real body is `0x80049A40`.
///
/// # Original (untabled)
/// - Address: `0x80049A30`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80049A40`)
/// - Table: slot 195 of `0x803084D0`, i.e. vtable offset `+0x314`
/// - Reach: `vcall(actor, 0x314)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::executeState_Swim()`
pub unsafe fn da_pl_base_execute_state_swim() {}

// ---------------------------------------------------------------------------
// 0x80049A20 - table slot 196 (vtable +0x318): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Named by slot 196 after slot 195's `0x80049A30` in the method array, so the
/// address order is inverted relative to the slot order.
///
/// # Original (untabled)
/// - Address: `0x80049A20`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80049A30`)
/// - Table: slot 196 of `0x803084D0`, i.e. vtable offset `+0x318`
/// - Reach: `vcall(actor, 0x318)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::finalizeState_Swim()`
pub unsafe fn da_pl_base_finalize_state_swim() {}

// ---------------------------------------------------------------------------
// 0x80049BB0 - table slot 198 (vtable +0x320): flag-0x86 pose refresh
// ---------------------------------------------------------------------------

/// Emote/pose refresh gated by event flag `0x86`.
///
/// With flag `0x86` clear the body plays the `0x8035431C` animation on actor
/// slot `+0x294` (argument `0`). With the flag set it first refreshes actor slot
/// `+0x448`, then, only while the attack pose `+0x14A4` is `0`, queries the
/// effect interface element `[[player+0xDE8]+4]+0x28` with
/// [`crate::resource::registry::m3d_fanm_is_stop`]. When that element reports its
/// bound, actor slot `+0x378` is called with `1` and the pose advances to `1`.
///
/// # Original (untabled)
/// - Address: `0x80049BB0`, 180 B (prologue `0x80049BB0`; `bclr` at
///   `0x80049C60`; next body `0x80049C70`)
/// - Table: slot 198 of `0x803084D0`, i.e. vtable offset `+0x320`
/// - Reach: `vcall(actor, 0x320)`
/// - Not in `functions.tsv`; no Ghidra export
/// - Evidence: `work/dol/main.elf` raw image (disassembly in
///   `work/wave242/laneE_disasm.txt`)
///
/// # Arguments
/// - `player`: gameplay player object. Reads event flag `0x86`, `+0x14A4`
///   (attack pose), `+0x60` (class vtable), `+0xDE8` (effect interface link).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four virtual calls and one interface query; may set `+0x14A4 = 1`.
///
/// # Safety
/// `player + 0x60` must hold a vtable with live `+0x294`, `+0x378` and `+0x448`
/// entries, and `[[player+0xDE8]+4]` must be a live interface object.
///
/// # Confidence
/// high - the flag id, the pose guard and both slot ids were read from the raw
/// words; the animation name is [`IFACE_NAME_8035431C`].
///
/// Symbol: `daPlBase_c::executeState_JumpDai()`
pub unsafe fn da_pl_base_execute_state_jump_dai(player: usize) {
    if da_pl_base_is_status(player, 0x86) == 0 {
        let _ = call_actor_slot3(player, 0x294, IFACE_NAME_8035431C, 0);
        return;
    }

    let _ = call_actor_slot1(player, 0x448);
    if crate::game::layouts::DaPlBase::at(player as usize).unk_14a4() == 0 {
        let interface = w22_effect_interface(player);
        if crate::resource::registry::m3d_fanm_is_stop(interface + 0x28) {
            let _ = call_actor_slot(player, 0x378, 1);
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(1);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80049B60 - table slot 199 (vtable +0x324): clear flags 0x14/0x15
// ---------------------------------------------------------------------------

/// Clears the two action flags and releases movement mode `0`.
///
/// Clears event flags `0x14` and `0x15`, then removes bit `0` of the movement
/// mask at `+0xEA4 + 0x12`. This is the teardown counterpart of the translated
/// slot-197 body [`da_pl_base_initialize_state_jump_dai`], which sets flags `0x14`/`0x15`/`0x86` and
/// requests movement mode `0`.
///
/// # Original (untabled)
/// - Address: `0x80049B60`, 72 B (prologue `0x80049B60`; `bclr` at
///   `0x80049BA4`; next body `0x80049BB0`)
/// - Table: slot 199 of `0x803084D0`, i.e. vtable offset `+0x324`
/// - Reach: `vcall(actor, 0x324)`
/// - Not in `functions.tsv`; no Ghidra export
/// - Evidence: `work/dol/main.elf` raw image (disassembly in
///   `work/wave242/laneE_disasm.txt`)
///
/// # Arguments
/// - `player`: gameplay player object. Reads the event-flag array at `+0x1014`
///   and the movement record at `+0xEA4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two flag-word read-modify-writes and one halfword clear.
///
/// # Safety
/// The event-flag ids must select words inside the actor, and `+0xEA4` must be a
/// writable movement record.
///
/// # Confidence
/// high - all three callees and their ids are explicit.
///
/// Symbol: `daPlBase_c::finalizeState_JumpDai()`
pub unsafe fn da_pl_base_finalize_state_jump_dai(player: usize) {
    da_pl_base_off_status(player, 0x14);
    da_pl_base_off_status(player, 0x15);
    d_ac_py_key_off_status(player + ACTOR_MOVE_STATE, 0);
}

// ---------------------------------------------------------------------------
// 0x80049E10 - table slot 200 (vtable +0x328): hit recoil from linked object
// ---------------------------------------------------------------------------

/// Starts the hit-recoil response toward the actor stored at `+0x1008`.
///
/// Sets event flags `0x16` and `0x14`, then looks the linked hit object up with
/// [`crate::resource::registry::f_manager_search_base_by_id`]. When the lookup succeeds it calls
/// that actor's `+0x10C` slot, records `(player, target, 5)` through
/// [`da_pl_base_set_no_hit_player`] and stores the player-to-target deltas at `+0x6DC`, `+0x6E0`
/// and `+0x6E4`.
///
/// Independently of the lookup it moves the current speed `+0x10C` into
/// `+0x6E8` and zeroes `+0x10C` and `+0xEC`. When the effect interface element
/// `+0x154` is not `0x14` it then plays effect `0x07` through the `+0x5C`
/// interface slot with the `0x80370E20`/`0x80370E24` floats and a zero third
/// component. Finally the pose `+0x14A4` becomes `1` when the movement record
/// `+0xEA4` still has data ([`d_ac_py_key_trigger_jump_buf`] over five words), otherwise `0`,
/// and the `+0x14AC` counter is cleared.
///
/// # Original (untabled)
/// - Address: `0x80049E10`, 308 B (prologue `0x80049E10`; `bclr` at
///   `0x80049F40`; next body `0x80049F50`)
/// - Table: slot 200 of `0x803084D0`, i.e. vtable offset `+0x328`
/// - Reach: `vcall(actor, 0x328)`
/// - Not in `functions.tsv`; no Ghidra export
/// - Evidence: `work/dol/main.elf` raw image (disassembly in
///   `work/wave242/laneE_disasm.txt`)
///
/// # Arguments
/// - `player`: gameplay player object. Reads `+0x1008` (linked actor id),
///   `+0xAC..+0xB4` (position), `+0x10C` (speed), `+0xDE8`/`+0xEA4`
///   (interfaces) and `+0x14A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the flags, `+0x6DC..+0x6E8`, `+0x10C`, `+0xEC`, `+0x14A4`,
/// `+0x14AC`; calls the target's `+0x10C` slot and the effect interface.
///
/// # Safety
/// `+0x1008` must be a bank id accepted by `0x80162D00`, the returned actor must
/// have a live `+0x60` vtable, and the interface must be live.
///
/// # Confidence
/// high - every load, store, call argument and branch was read from the raw
/// words; only the gameplay name of the linked actor is unknown.
///
/// Symbol: `daPlBase_c::initializeState_PlayerJumpDai()`
pub unsafe fn da_pl_base_initialize_state_player_jump_dai(player: usize) {
    da_pl_base_on_status(player, 0x16);
    da_pl_base_on_status(player, 0x14);

    let target =
        crate::resource::registry::f_manager_search_base_by_id(crate::game::layouts::DaPlBase::at(player as usize).unk_1008()) as usize;
    if target != 0 {
        let _ = e242_call_object_slot1(target, 0x10C);
        da_pl_base_set_no_hit_player(player, target as u32, 5);

        // observed 0x80049e70..0x80049ea8: player - target, one component each.
        let x = DBaseActor::at(player as usize).pos().x() - DBaseActor::at(target as usize).pos().x();
        let y = DBaseActor::at(player).pos().y() - DBaseActor::at(target as usize).pos().y();
        let z = DBaseActor::at(player).pos().z() - DBaseActor::at(target as usize).pos().z();
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_6dc(x);
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_6e0(y);
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_6e4(z);
    }

    crate::game::layouts::DaPlBase::at(player as usize).set_unk_6e8(DBaseActor::at(player as usize).forward_speed());
    DBaseActor::at(player as usize).set_forward_speed(W22_ZERO);
    DBaseActor::at(player as usize).speed().set_y(W22_ZERO);

    let interface = w22_effect_interface(player);
    if DPyMdlBase::at(interface as usize).unk_154() != 0x14 {
        let _ = call_interface_slot_f32x3(
            interface,
            0x5C,
            read_f32(W22_EFFECT_80370E20),
            read_f32(W22_EFFECT_80370E24),
            W22_ZERO,
            7,
        );
    }

    if d_ac_py_key_trigger_jump_buf(player + ACTOR_MOVE_STATE, 5) != 0 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(1);
    } else {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(0);
    }
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_14ac(0);
}

// ---------------------------------------------------------------------------
// 0x80049FA0 - table slot 201 (vtable +0x32C): pose follow-up by +0x14AC
// ---------------------------------------------------------------------------

/// Continues the hit pose for the actor stored at `+0x1008`.
///
/// The linked actor is resolved first. Without one, or when bit `1` of
/// `+0x10D4` is set, the body plays the `0x8035431C` animation on slot `+0x294`;
/// the flagged path also writes `30` to `+0x6EC`, then returns.
///
/// Otherwise it records `(player, target, 5)`, refreshes actor slot `+0x448`
/// and, when the interface element `+0x154` equals `7` and reports its bound,
/// calls actor slot `+0x378` with `1`.
///
/// The pose word `+0x14A4` then selects:
/// * `0`: below five ticks of `+0x14AC`, [`d_ac_py_key_trigger_jump`] may advance the pose to
///   `1`; from five ticks on, [`da_pl_base_is_mame_action`], [`d_ac_py_key_button_jump`] and a fallback
///   choose between three `+0x3FC` effect strengths (`3.278`, `3.828`, `4.628`)
///   with the `+0x6E8` vertical speed and the `(0, 0)` / `(0, 2)` / `(2, 0)`
///   flag tails.
/// * `1`: above five ticks, one `+0x3FC` call with strength `3.828` when
///   [`da_pl_base_is_mame_action`] holds, else `4.428`, a zero second float and the `(1, 2)`
///   tail.
/// * any other value: nothing.
///
/// Every `+0x3FC` call returns straight away. All other paths (no effect
/// call) end by calling the target's `+0x110` slot with `(+0x14AC, 5)` and
/// incrementing `+0x14AC`.
///
/// # Original (untabled)
/// - Address: `0x80049FA0`, 620 B (prologue `0x80049FA0`; `bclr` at
///   `0x8004A208`; next body `0x8004A210`)
/// - Table: slot 201 of `0x803084D0`, i.e. vtable offset `+0x32C`
/// - Reach: `vcall(actor, 0x32C)`
/// - Not in `functions.tsv`; no Ghidra export
/// - Evidence: `work/dol/main.elf` raw image (disassembly in
///   `work/wave242/laneE_disasm.txt`)
///
/// # Arguments
/// - `player`: gameplay player object. Reads `+0x1008`, `+0x10D4`, `+0x14A4`,
///   `+0x14AC`, `+0x6E8`, `+0x6EC`, `+0xDE8` and `+0xEA4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x6EC`, `+0x14A4` and `+0x14AC`; up to six actor/interface virtual
/// calls and two movement-record queries.
///
/// # Safety
/// The linked actor and the effect interface must be live, and `+0x60` must hold
/// a vtable with the `+0x294`, `+0x378`, `+0x3FC` and `+0x448` entries used
/// here.
///
/// # Confidence
/// high - every branch displacement, constant load and argument register was
/// read from the raw words. Note the deliberate boundary asymmetry: pose `0`
/// enters its effect block at `>= 5`, pose `1` at `> 5`.
///
/// Symbol: `daPlBase_c::executeState_PlayerJumpDai()`
pub unsafe fn da_pl_base_execute_state_player_jump_dai(player: usize) {
    let target =
        crate::resource::registry::f_manager_search_base_by_id(crate::game::layouts::DaPlBase::at(player as usize).unk_1008()) as usize;
    if target == 0 {
        let _ = call_actor_slot3(player, 0x294, IFACE_NAME_8035431C, 0);
        return;
    }
    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 2) != 0 {
        let _ = call_actor_slot3(player, 0x294, IFACE_NAME_8035431C, 0);
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_6ec(30);
        return;
    }

    da_pl_base_set_no_hit_player(player, target as u32, 5);
    let _ = call_actor_slot1(player, 0x448);

    let interface = w22_effect_interface(player);
    if DPyMdlBase::at(interface as usize).unk_154() == 7
        && crate::resource::registry::m3d_fanm_is_stop(interface + 0x28)
    {
        let _ = call_actor_slot(player, 0x378, 1);
    }

    let counter = crate::game::layouts::DaPlBase::at(player as usize).unk_14ac();
    match crate::game::layouts::DaPlBase::at(player as usize).unk_14a4() {
        // observed 0x8004a0a8..0x8004a170
        0 => {
            if counter >= 5 {
                if da_pl_base_is_mame_action(player) != 0 {
                    let _ = e242_call_effect_3fc(
                        player,
                        read_f32(W91_HIT_STRENGTH_AIR_8042B8E4),
                        crate::game::layouts::DaPlBase::at(player as usize).unk_6e8(),
                        0,
                        0,
                    );
                } else if d_ac_py_key_button_jump(player + ACTOR_MOVE_STATE) != 0 {
                    let _ = e242_call_effect_3fc(
                        player,
                        E242_EFFECT_STRENGTH_8042B8E8,
                        crate::game::layouts::DaPlBase::at(player as usize).unk_6e8(),
                        0,
                        2,
                    );
                } else {
                    let _ = e242_call_effect_3fc(
                        player,
                        E242_EFFECT_STRENGTH_8042B8EC,
                        crate::game::layouts::DaPlBase::at(player as usize).unk_6e8(),
                        2,
                        0,
                    );
                }
                // 0x8004a108/144/170: `b 0x8004a1ec`, the epilogue; the
                // target's +0x110 call and the counter increment are skipped.
                return;
            } else if d_ac_py_key_trigger_jump(player + ACTOR_MOVE_STATE) {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(1);
            }
        }
        // observed 0x8004a174..0x8004a1c0
        1 => {
            if counter > 5 {
                let strength = if da_pl_base_is_mame_action(player) != 0 {
                    E242_EFFECT_STRENGTH_8042B8E8
                } else {
                    E242_EFFECT_STRENGTH_8042B8F0
                };
                let _ = e242_call_effect_3fc(player, strength, W22_ZERO, 1, 2);
                // 0x8004a1c0: `b 0x8004a1ec`, straight to the epilogue.
                return;
            }
        }
        _ => {}
    }

    // observed 0x8004a1c4..0x8004a1e8: target slot +0x110, then ++counter.
    let _ = e242_call_object_slot3(
        target,
        0x110,
        crate::game::layouts::DaPlBase::at(player as usize).unk_14ac(),
        5,
    );
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_14ac(crate::game::layouts::DaPlBase::at(player as usize).unk_14ac().wrapping_add(1));
}

// ---------------------------------------------------------------------------
// 0x80049F50 - table slot 202 (vtable +0x330): clear flags 0x16/0x14
// ---------------------------------------------------------------------------

/// Clears event flags `0x16` and `0x14` and forgets the linked actor.
///
/// This is the mirror of the opening of [`da_pl_base_initialize_state_player_jump_dai`]: the two flags it sets
/// are cleared here, and the `+0x1008` link word is zeroed.
///
/// # Original (untabled)
/// - Address: `0x80049F50`, 68 B (prologue `0x80049F50`; `bclr` at
///   `0x80049F90`; next body `0x80049FA0`)
/// - Table: slot 202 of `0x803084D0`, i.e. vtable offset `+0x330`
/// - Reach: `vcall(actor, 0x330)`
/// - Not in `functions.tsv`; no Ghidra export
/// - Evidence: `work/dol/main.elf` raw image (disassembly in
///   `work/wave242/laneE_disasm.txt`)
///
/// # Arguments
/// - `player`: gameplay player object. Reads the event-flag array at `+0x1014`
///   and writes `+0x1008`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two flag-word read-modify-writes and one word store.
///
/// # Safety
/// The event-flag ids must select words inside the actor, and `+0x1008` must be
/// writable.
///
/// # Confidence
/// high - both flag ids and the store are explicit.
///
/// Symbol: `daPlBase_c::finalizeState_PlayerJumpDai()`
pub unsafe fn da_pl_base_finalize_state_player_jump_dai(player: usize) {
    da_pl_base_off_status(player, 0x16);
    da_pl_base_off_status(player, 0x14);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1008(0);
}

// ---------------------------------------------------------------------------
// 0x8004A510 - table slot 204 (vtable +0x338): Wm_mr_sprisesmoke + speed
// ---------------------------------------------------------------------------

/// Spawns `Wm_mr_sprisesmoke` and refreshes the facing-relative speed target.
///
/// When the owner index at `+0x38D` is non-negative the body sends the
/// `Wm_mr_sprisesmoke` effect through `0x8008FBA0` with the owner-table object
/// loaded from [`OWNER_TABLE_8042A008`], the effect link `player + 0x6F8` and
/// the player position `+0xAC`. If the `+0x14A8` action timer is clear it arms
/// eight frames and posts the eight-frame `0x800D8BB0` row for the same owner.
///
/// It then refreshes actor slot `+0x448`. While the attack pose is `1` it calls
/// [`da_pl_base_gravity_set`] and actor slot `+0x44C`; when `+0xEC` is at or below zero, or
/// bit `1` of `+0x10D4` is clear, it calls actor slot `+0x3A8` and returns.
///
/// The remaining path queries the movement record with [`d_ac_py_key_button_walk`]: when a
/// direction matched, `+0x110` becomes `0.35 * 0x8042B840[out]` (i.e. `+0.35`
/// or `-0.35`); otherwise `+0x110` is zero. `abs(+0x10C)` above `0.35` writes
/// the `0.1` rate to `+0x11C`, otherwise `0.04`.
///
/// # Original (untabled)
/// - Address: `0x8004A510`, 352 B (prologue `0x8004A510`; `bclr` at
///   `0x8004A66C`; next body `0x8004A670`)
/// - Table: slot 204 of `0x803084D0`, i.e. vtable offset `+0x338`
/// - Reach: `vcall(actor, 0x338)`
/// - Not in `functions.tsv`; no Ghidra export
/// - Evidence: `work/dol/main.elf` raw image (disassembly in
///   `work/wave242/laneE_disasm.txt`); the `0.35`/`0.04` words
///   `0x8042B8F8`/`0x8042B8FC` were re-read from the image
///
/// # Arguments
/// - `player`: gameplay player object. Reads `+0x38D` (owner index), `+0x14A8`
///   (action timer), `+0x14A4` (pose), `+0x10D4` (state flags), `+0xAC`
///   (position), `+0x10C` (speed), `+0xEC`, `+0xEA4` (movement record).
///
/// # Returns
/// Nothing on the slot-`+0x3A8` path; otherwise the speed fields are updated and
/// the function returns normally.
///
/// # Side effects
/// One `0x8008FBA0` spawn, one `0x800D8BB0` write, up to three actor virtuals,
/// and stores to `+0x14A8`, `+0x110` and `+0x11C`.
///
/// # Safety
/// The owner table pointer, the class vtable and the movement record must all be
/// live; `+0x38D` must be a valid owner index.
///
/// # Confidence
/// high - the object load (`lwz r3, r13-0x5678`), the string address
/// `0x80307CA8`, every float and both boundary tests were read from the raw
/// words.
///
/// Symbol: `daPlBase_c::executeState_Funsui()`
pub unsafe fn da_pl_base_execute_state_funsui(player: usize) {
    let owner = DActor::at(player as usize).owner_player();
    if owner >= 0 {
        // 0x8004A528: `extsb. r3,r0` leaves the sign-extended owner index in r3,
        // which is what 0x8008FBA0 gets.
        platform::call7(
            0x8008_FBA0,
            owner as i32 as u32,
            (player + crate::game::layouts::DaPlBase::OFFSET_UNK_6F8) as u32,
            0x8030_7CA8 /* "Wm_mr_sprisesmoke" in main.dol */,
            0,
            (player + ACTOR_POS) as u32,
            0,
            0,
        );

        if DaPlBase::at(player as usize).unk_14a8() == 0 {
            DaPlBase::at(player as usize).set_unk_14a8(8);
            platform::call5(
                0x800D_8BB0,
                platform::read_u32(OWNER_TABLE_8042A008),
                owner as i32 as u32,
                8,
                0,
                0,
            );
        }
    }

    let _ = call_actor_slot1(player, 0x448);

    if DaPlBase::at(player as usize).unk_14a4() == 1 {
        platform::call1(0x8004_C480, player as u32);
        let _ = call_actor_slot1(player, 0x44C);
        // 0x8004A5C4..0x8004A5D8: `+0xEC <= 0`, or bit 1 of `+0x10D4` SET,
        // takes the `+0x3A8` path.
        if DBaseActor::at(player as usize).speed().y() <= W22_ZERO
            || (DaPlBase::at(player as usize).flags_10d4() & 2) != 0
        {
            let _ = call_actor_slot1(player, 0x3A8);
            return;
        }
    }

    let mut direction = crate::platform::GuestLocal::new( [0u32; 1]);
    if platform::call2(
        0x8005_E7A0,
        (player + ACTOR_MOVE_STATE) as u32,
        direction.as_mut_ptr() as u32,
    ) != 0
    {
        let facing = platform::read_u32(direction.as_ptr() as usize) as usize;
        DBaseActor::at(player as usize).set_forward_speed_target(E242_SPEED_TARGET_035
                * read_f32(W18_DIRECTION_TABLE_8042B840 + facing * 4));
    } else {
        DBaseActor::at(player as usize).set_forward_speed_target(W22_ZERO);
    }

    if DBaseActor::at(player as usize).forward_speed().abs() > E242_SPEED_TARGET_035 {
        DBaseActor::at(player as usize).set_accel(W22_TENTH);
    } else {
        DBaseActor::at(player as usize).set_accel(E242_ANIM_RATE_LOW_004);
    }
}

// ---------------------------------------------------------------------------
// 0x8004A670 - table slot 206 (vtable +0x340): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// The method array names this slot after the translated `0x8004A510`
/// (slot 204). The next bodies by address are the two empty leaves
/// `0x8004A680` (slot 208) and `0x8004A690` (slot 207), then the real body
/// `0x8004A6A0`.
///
/// # Original (untabled)
/// - Address: `0x8004A670`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x8004A680`)
/// - Table: slot 206 of `0x803084D0`, i.e. vtable offset `+0x340`
/// - Reach: `vcall(actor, 0x340)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::initializeState_Kani()`
pub unsafe fn da_pl_base_initialize_state_kani() {}

// ===========================================================================
// Player-class vtable `0x803084C8`, method array `0x803084D0` (wave 243, lane E)
// ===========================================================================
//
// Continuation from slot 206 (wave 242 lane E). Walking the method array
// forward from slot 207, the next twelve slots that still lack a translated
// `fn_<addr>` body anywhere in `src` are **207, 208, 210, 212, 213, 214, 215,
// 216, 217, 218, 219, 220**. Slots 209 (`0x8004A830`), 211 (`0x8004A8C0`) and
// 225 (`0x80047630`) already have bodies in `game::player`.
//
// | slot | table word | vtable offset | target | extent | role |
// |---:|---|---:|---|---:|---|
// | 207 | `0x8030880C` | `+0x344` | `0x8004A690` | 4 B | empty leaf |
// | 208 | `0x80308810` | `+0x348` | `0x8004A680` | 4 B | empty leaf |
// | 210 | `0x80308818` | `+0x350` | `0x8004AA50` | 4 B | empty leaf |
// | 212 | `0x80308820` | `+0x358` | `0x8004AA60` | 24 B | mirror `+0x14A0` into `+0x6F0`, flag `3` |
// | 213 | `0x80308824` | `+0x35C` | `0x8004AAC0` | 180 B | motion refresh + dispatch record call |
// | 214 | `0x80308828` | `+0x360` | `0x8004AA80` | 60 B | clear flags `3`/`0x24` |
// | 215 | `0x8030882C` | `+0x364` | `0x8004AFE0` | 164 B | movement mode `4`, effect `0`, angle reset |
// | 216 | `0x80308830` | `+0x368` | `0x8004B0D0` | 132 B | motion refresh + zero-speed pose |
// | 217 | `0x80308834` | `+0x36C` | `0x8004B090` | 60 B | clear flag `0x12`, movement mode `4` |
// | 218 | `0x80308838` | `+0x370` | `0x800588C0` | 8 B | constant `0` answer |
// | 219 | `0x8030883C` | `+0x374` | `0x8004AB80` | 8 B | constant `0` answer |
// | 220 | `0x80308840` | `+0x378` | `0x800475E0` | 4 B | empty leaf |
//
// The twelve bodies measure **648 B**: four bare `bclr` hooks (16 B), two
// `li r3,0` leaves (16 B) and six real bodies (616 B).
//
// Table order is not address order. Slot 207 names `0x8004A690` while slot 208
// names the lower `0x8004A680`, and slots 213/214 name `0x8004AAC0`/
// `0x8004AA80` in the same inverted shape. The reconstruction follows the
// method-array order.
//
// None of the twelve is a `functions.tsv` row: no Ghidra export, no
// `ledger/agents/` entry, and every body carries `# Original (untabled)`.
// Extents run from the prologue to the `bclr` word (or the tail `b`), and the
// zero words between neighbours are alignment padding.
//
// Sharing:
// * Slots 207, 208, 212-218 also appear at the same index in the second method
//   array `0x8032679C`; slots 212-217 in addition form the six-entry run
//   `0x80325778..0x8032578C` in exactly the same order, i.e. a small interface
//   table that reuses these six bodies.
// * `0x8004AA50`, `0x8004AB80` and `0x800475E0` appear only in the
//   player-class array.
// * Slot 219 (`0x8004AB80`, constant `0`) is the default target of the `+0x374`
//   virtual that [`da_pl_base_execute_state_anime_play`] calls, so on this class that probe is always
//   false.
//
// `0x8042B878` is [`W87_ZERO_8042B878`], `0x8035431C` is
// [`IFACE_NAME_8035431C`], and `0x80370DCC`/`0x80370DD0` are the module's
// existing [`W18_EFFECT_TABLE_X_80370DCC`]/[`W18_EFFECT_TABLE_Y_80370DD0`], so
// the only new constant is the dispatch-record table.

/// Static 12-byte dispatch records at `0x802EEA78`, indexed by the pose id that
/// [`da_pl_base_initialize_state_anime_play`] mirrors into `player + 0x6F0`.
///
/// `// inferred:` same shape as [`W22_POSE_TABLE_80307C54`] - the first two
/// words are read by the member-pointer helper `0x802DCBFC` and the third is
/// its jump base; here the index is `+0x6F0` (scaled by `mulli ...,12`), not the
/// attack pose `+0x14A4`.
pub(crate) const E243_STATE_TABLE_802EEA78: usize = 0x802E_EA78;

// ---------------------------------------------------------------------------
// 0x8004A690 - table slot 207 (vtable +0x344): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// The method array names this body before slot 208's lower-address
/// `0x8004A680`; both sit between the empty slot-206 hook [`da_pl_base_initialize_state_kani`] and
/// the real body `0x8004A6A0`. The same word is also slot 207 of the
/// `0x8032679C` method array.
///
/// # Original (untabled)
/// - Address: `0x8004A690`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x8004A6A0`)
/// - Table: slot 207 of `0x803084D0`, i.e. vtable offset `+0x344`
/// - Reach: `vcall(actor, 0x344)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::executeState_Kani()`
pub unsafe fn da_pl_base_execute_state_kani() {}

// ---------------------------------------------------------------------------
// 0x8004A680 - table slot 208 (vtable +0x348): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// The address-order neighbour of slot 207; the two hooks are the last pair of
/// `bclr` words before the `+0x10D4`-testing body at `0x8004A6A0`. The same
/// word is also slot 208 of the `0x8032679C` method array.
///
/// # Original (untabled)
/// - Address: `0x8004A680`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x8004A690`)
/// - Table: slot 208 of `0x803084D0`, i.e. vtable offset `+0x348`
/// - Reach: `vcall(actor, 0x348)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::finalizeState_Kani()`
pub unsafe fn da_pl_base_finalize_state_kani() {}

// ---------------------------------------------------------------------------
// 0x8004AA50 - table slot 210 (vtable +0x350): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Sits between the epilogue of [`da_pl_base_update_cloud_move`] and slot 212's
/// [`da_pl_base_initialize_state_anime_play`]; it is the only body in the `0x8004A950..0x8004AA60` gap and
/// is named only by the player-class array.
///
/// # Original (untabled)
/// - Address: `0x8004AA50`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x8004AA60`)
/// - Table: slot 210 of `0x803084D0`, i.e. vtable offset `+0x350`
/// - Reach: `vcall(actor, 0x350)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::executeState_Cloud()`
pub unsafe fn da_pl_base_execute_state_cloud() {}

// ---------------------------------------------------------------------------
// 0x8004AA60 - table slot 212 (vtable +0x358): mirror +0x14A0 into +0x6F0
// ---------------------------------------------------------------------------

/// Copies the `+0x14A0` state word into `+0x6F0` and raises event flag `3`
/// when the copied value is non-zero.
///
/// The two fields are the same selector at two stages of the state machine:
/// `+0x14A0` is the word stored by [`da_pl_base_change_state`] (behind the same flag `3`)
/// and tested by [`da_pl_base_set_hip_attack_attack_fall`], while `+0x6F0` is what [`da_pl_base_execute_state_anime_play`]
/// multiplies by `12` to index [`E243_STATE_TABLE_802EEA78`]. With `+0x14A0`
/// zero the function returns before the flag store (`beqlr`), which is why
/// [`da_pl_base_finalize_state_anime_play`] can clear flag `3` unconditionally.
///
/// The final `b 0x80056C70` is a tail call, not a nested call: the player is
/// still live in `r3` and `3` in `r4`.
///
/// # Original (untabled)
/// - Address: `0x8004AA60`, 24 B (`lwz r0,0x14a0(r3)`; `stw r0,0x6f0(r3)`;
///   `cmpi cr0,0,r0,0`; `bclr 12,2` at `0x8004AA6C`; `li r4,3`;
///   `b 0x80056C70` at `0x8004AA74`)
/// - Table: slot 212 of `0x803084D0`, i.e. vtable offset `+0x358`; also slot
///   212 of `0x8032679C` and entry 0 of the `0x80325778` run
/// - Reach: `vcall(actor, 0x358)`
/// - Not in `functions.tsv`; no Ghidra export
/// - Evidence: `work/dol/main.elf` raw image (disassembly in
///   `work/wave243/laneE_dis.txt`)
///
/// # Arguments
/// - `player`: gameplay player object. Reads `+0x14A0`, writes `+0x6F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One word store and, on the non-zero path, event flag `3` through the tail
/// call to [`da_pl_base_on_status`].
///
/// # Safety
/// `player` must be a live player actor and `+0x6F0` writable.
///
/// # Confidence
/// high - both offsets, the zero test and the tail branch were read from the
/// raw words.
///
/// Symbol: `daPlBase_c::initializeState_AnimePlay()`
pub unsafe fn da_pl_base_initialize_state_anime_play(player: usize) {
    let state = crate::game::layouts::DaPlBase::at(player as usize).unk_14a0();
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_6f0(state);
    if state != 0 {
        da_pl_base_on_status(player, 3);
    }
}

// ---------------------------------------------------------------------------
// 0x8004AAC0 - table slot 213 (vtable +0x35C): motion refresh + dispatch
// ---------------------------------------------------------------------------

/// Refreshes the model, motion and animation state, then runs one
/// member-pointer dispatch selected by `+0x6F0`.
///
/// The opening sequence is identical in shape to [`da_pl_base_execute_state_slip`] and
/// [`da_pl_base_execute_state_wait_jump`]: the `+0x3C4` virtual returns the model record pointer, its
/// first float is copied into `+0x114`, then actor slot `+0x44C`,
/// [`da_pl_base_move_speed_set`] and [`da_pl_base_power_set`] refresh speed and animation.
///
/// The dispatch is gated twice. With event flag `3` clear the class's `+0x374`
/// virtual is probed; a non-zero answer returns immediately. On this class
/// `+0x374` is slot 219 [`da_pl_base_check_walk_next_action`], a constant `0`, so the probe only
/// matters for subclasses. Unless that gate returned, `0x802DCBFC` is called
/// with `r12 = 0x802EEA78 + 12 * (+0x6F0)`.
///
/// # Original (untabled)
/// - Address: `0x8004AAC0`, 180 B (prologue `0x8004AAC0`; `bclr` at
///   `0x8004AB70`; next body `0x8004AB80`)
/// - Table: slot 213 of `0x803084D0`, i.e. vtable offset `+0x35C`; also slot
///   213 of `0x8032679C` and entry 1 of the `0x80325778` run
/// - Reach: `vcall(actor, 0x35C)`
/// - Not in `functions.tsv`; no Ghidra export
/// - Evidence: `work/dol/main.elf` raw image (disassembly in
///   `work/wave243/laneE_dis.txt`)
///
/// # Arguments
/// - `player`: gameplay player object. Reads `+0x60` (vtable), `+0x6F0`
///   (dispatch index) and, through the callees, the speed and animation fields.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x114`; calls the `+0x3C4`, `+0x44C`, `+0x374` virtuals,
/// [`da_pl_base_move_speed_set`], [`da_pl_base_power_set`], [`da_pl_base_is_status`] and `0x802DCBFC`.
///
/// # Safety
/// `player + 0x60` must hold a live vtable whose `+0x3C4` entry returns a
/// readable pointer, and `+0x6F0` must index a readable 12-byte record.
///
/// # Confidence
/// high - the register setup, the three virtual slot ids, the flag id and the
/// `mulli ...,12` index were read from the raw words; the `0x802DCBFC` call now
/// builds `r12 = 0x802EEA78 + 12 * (+0x6F0)` and forwards the table base in
/// `r4` through [`interface_call2`]. The base is `0x802EEA78`, not
/// `0x802FEA78`: `addi r4,r4,-5512` is the signed immediate -0x1588.
///
/// Symbol: `daPlBase_c::executeState_AnimePlay()`
pub unsafe fn da_pl_base_execute_state_anime_play(player: usize) {
    let model = call_actor_slot1(player, 0x3C4) as usize;
    DBaseActor::at(player as usize).set_gravity(ActUnkDaPlBaseExecuteStateAnimePlayModel::at(model).unk_0());

    let _ = call_actor_slot1(player, 0x44C);
    da_pl_base_move_speed_set(player);
    da_pl_base_power_set(player);

    if da_pl_base_is_status(player, 3) == 0 && call_actor_slot1(player, 0x374) != 0 {
        return;
    }

    // observed 0x8004AB40..0x8004AB58: `lwz r0,0x6F0(r31)`, `lis r4,0x802F`,
    // `addi r4,r4,-5512` (= 0x802EEA78: the signed 16-bit immediate is -0x1588,
    // not 0xEA78 of 0x802F), `mulli r0,r0,12`, `add r12,r4,r0`, then
    // `bl 0x802DCBFC` with r3 = player and r4 still holding the table base.
    // Every record in the six-entry table is `{0, -1, handler}`, so the
    // dispatcher takes the direct-call path and the receiver stays `player`.
    let _ = interface_call2::<u32>(
        E243_STATE_TABLE_802EEA78,
        player as u32,
        crate::game::layouts::DaPlBase::at(player as usize).unk_6f0().wrapping_mul(12),
        E243_STATE_TABLE_802EEA78 as u32,
    );
}

// ---------------------------------------------------------------------------
// 0x8004AA80 - table slot 214 (vtable +0x360): clear flags 3/0x24
// ---------------------------------------------------------------------------

/// Clears event flags `3` and `0x24`.
///
/// The counterpart of [`da_pl_base_initialize_state_anime_play`], which raises flag `3` when the state
/// word is non-zero, and of the `0x24` gate used by the neighbour bodies. No
/// other state is touched.
///
/// # Original (untabled)
/// - Address: `0x8004AA80`, 60 B (prologue `0x8004AA80`; `bclr` at
///   `0x8004AAB8`; next body `0x8004AAC0`)
/// - Table: slot 214 of `0x803084D0`, i.e. vtable offset `+0x360`; also slot
///   214 of `0x8032679C` and entry 2 of the `0x80325778` run
/// - Reach: `vcall(actor, 0x360)`
/// - Not in `functions.tsv`; no Ghidra export
/// - Evidence: `work/dol/main.elf` raw image (disassembly in
///   `work/wave243/laneE_dis.txt`)
///
/// # Arguments
/// - `player`: gameplay player object. Passed straight to the two flag calls.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two flag-word read-modify-writes (`3`, `0x24`).
///
/// # Safety
/// The event-flag ids must select words inside the actor.
///
/// # Confidence
/// high - both ids are literal `li r4` immediates before the
/// `0x80056CB0` calls.
///
/// Symbol: `daPlBase_c::finalizeState_AnimePlay()`
pub unsafe fn da_pl_base_finalize_state_anime_play(player: usize) {
    da_pl_base_off_status(player, 3);
    da_pl_base_off_status(player, 0x24);
}

// ---------------------------------------------------------------------------
// 0x8004AFE0 - table slot 215 (vtable +0x364): mode 4, effect 0, angle reset
// ---------------------------------------------------------------------------

/// Starts movement mode `4`, raises flag `0x12`, stops horizontal speed, sends
/// effect `0` and reseeds the `+0x102` angle.
///
/// The call order is: actor slot `+0x43C` with argument `5` (a subclass hook),
/// event flag `0x12`, [`d_ac_py_key_on_status`] with mode `4` (which clears the opposite
/// side's movement bit and raises bit `4` of the `+0x12` mask), then
/// `+0x10C = 0`.
///
/// The effect goes through the `+0x5C` interface method of
/// `[[player+0xDE8]+4]` with id `0`, the two floats at
/// [`W18_EFFECT_TABLE_X_80370DCC`]/[`W18_EFFECT_TABLE_Y_80370DD0`] (entry `0` of
/// that 12-byte table) and a zero third component.
///
/// Finally actor slot `+0x444` receives the `+0x348` direction byte and its
/// answer is stored as the halfword at `+0x102`, i.e. the same "select the
/// angle for this facing" pair used by [`da_pl_base_demo_anm_boss_attention`].
///
/// # Original (untabled)
/// - Address: `0x8004AFE0`, 164 B (prologue `0x8004AFE0`; `bclr` at
///   `0x8004B080`; next body `0x8004B090`)
/// - Table: slot 215 of `0x803084D0`, i.e. vtable offset `+0x364`; also slot
///   215 of `0x8032679C` and entry 3 of the `0x80325778` run
/// - Reach: `vcall(actor, 0x364)`
/// - Not in `functions.tsv`; no Ghidra export
/// - Evidence: `work/dol/main.elf` raw image (disassembly in
///   `work/wave243/laneE_dis.txt`)
///
/// # Arguments
/// - `player`: gameplay player object. Reads `+0x60` (vtable), `+0xDE8`
///   (effect interface) and `+0x348` (direction byte).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x10C` and `+0x102`; calls the `+0x43C`/`+0x444` virtuals, two flag
/// helpers, [`d_ac_py_key_on_status`] and the interface `+0x5C` method.
///
/// # Safety
/// The class vtable and the effect interface must be live, and `+0xEA4` must be
/// a writable movement record.
///
/// # Confidence
/// high - every constant, slot id and the `sth` width were read from the raw
/// words.
///
/// Symbol: `daPlBase_c::initializeState_WaitJump()`
pub unsafe fn da_pl_base_initialize_state_wait_jump(player: usize) {
    let _ = call_actor_slot(player, 0x43C, 5);
    da_pl_base_on_status(player, 0x12);
    d_ac_py_key_on_status(player + ACTOR_MOVE_STATE, 4);
    DBaseActor::at(player as usize).set_forward_speed(W22_ZERO);

    let interface = w22_effect_interface(player);
    let _ = call_interface_slot_f32x3(
        interface,
        0x5C,
        read_f32(W18_EFFECT_TABLE_X_80370DCC),
        read_f32(W18_EFFECT_TABLE_Y_80370DD0),
        W22_ZERO,
        0,
    );

    let direction = DActor::at(player as usize).facing() as u32;
    let angle = call_actor_slot(player, 0x444, direction);
    DBaseActor::at(player as usize).angle().set_y((angle as u16) as i16);
}

// ---------------------------------------------------------------------------
// 0x8004B090 - table slot 217 (vtable +0x36C): clear flag 0x12, mode 4
// ---------------------------------------------------------------------------

/// Clears event flag `0x12` and clears movement bit `4` of `+0xEA4 + 0x12`.
///
/// This is the teardown of the pair opened by [`da_pl_base_initialize_state_wait_jump`], which raises the
/// same flag and asks [`d_ac_py_key_on_status`] for mode `4` (that helper clears the
/// opposite side and sets bit `4`; this body clears bit `4` directly through
/// [`d_ac_py_key_off_status`]).
///
/// # Original (untabled)
/// - Address: `0x8004B090`, 60 B (prologue `0x8004B090`; `bclr` at
///   `0x8004B0C8`; next body `0x8004B0D0`)
/// - Table: slot 217 of `0x803084D0`, i.e. vtable offset `+0x36C`; also slot
///   217 of `0x8032679C` and entry 5 of the `0x80325778` run
/// - Reach: `vcall(actor, 0x36C)`
/// - Not in `functions.tsv`; no Ghidra export
/// - Evidence: `work/dol/main.elf` raw image (disassembly in
///   `work/wave243/laneE_dis.txt`)
///
/// # Arguments
/// - `player`: gameplay player object; the movement record at `+0xEA4` is the
///   callee's first argument.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One flag-word read-modify-write and one halfword clear.
///
/// # Safety
/// Flag `0x12` must select a word inside the actor and `+0xEA4` must be a
/// writable movement record.
///
/// # Confidence
/// high - the flag id `0x12`, the record offset and the bit index `4` are
/// literal.
///
/// Symbol: `daPlBase_c::finalizeState_WaitJump()`
pub unsafe fn da_pl_base_finalize_state_wait_jump(player: usize) {
    da_pl_base_off_status(player, 0x12);
    d_ac_py_key_off_status(player + ACTOR_MOVE_STATE, 4);
}

// ---------------------------------------------------------------------------
// 0x8004B0D0 - table slot 216 (vtable +0x368): motion refresh + zero-speed pose
// ---------------------------------------------------------------------------

/// Runs the standard motion refresh and switches to the idle animation when the
/// vertical speed is at or below zero.
///
/// The refresh is the same four-step sequence as the opening of
/// [`da_pl_base_execute_state_slip`]: [`da_pl_base_gravity_set`] (ground/air speed source), actor slot
/// `+0x44C`, [`da_pl_base_move_speed_set`] (horizontal-speed target) and [`da_pl_base_air_power_set`]
/// (alternate animation-rate table).
///
/// The gate is the CodeWarrior `fcmpo`/`cror 2,0,2` form of "`+0xEC <= 0`"
/// (`LT` or `EQ`). When it holds the body plays the `0x8035431C` animation on
/// actor slot `+0x294` with argument `0`; otherwise it falls straight through
/// to the epilogue.
///
/// # Original (untabled)
/// - Address: `0x8004B0D0`, 132 B (prologue `0x8004B0D0`; `bclr` at
///   `0x8004B150`; next body `0x8004B160`)
/// - Table: slot 216 of `0x803084D0`, i.e. vtable offset `+0x368`; also slot
///   216 of `0x8032679C` and entry 4 of the `0x80325778` run
/// - Reach: `vcall(actor, 0x368)`
/// - Not in `functions.tsv`; no Ghidra export
/// - Evidence: `work/dol/main.elf` raw image (disassembly in
///   `work/wave243/laneE_dis.txt`)
///
/// # Arguments
/// - `player`: gameplay player object. Reads `+0xEC` (vertical speed) and
///   `+0x60` (vtable); the callees read the speed and animation fields.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to two virtual calls and three callees; the callees write the speed and
/// animation-rate fields.
///
/// # Safety
/// `player + 0x60` must hold a live vtable with the `+0x294` and `+0x44C`
/// entries used here.
///
/// # Confidence
/// high - the comparison idiom, the animation name and the slot ids were read
/// from the raw words.
///
/// Symbol: `daPlBase_c::executeState_WaitJump()`
pub unsafe fn da_pl_base_execute_state_wait_jump(player: usize) {
    da_pl_base_gravity_set(player);
    let _ = call_actor_slot1(player, 0x44C);
    da_pl_base_move_speed_set(player);
    da_pl_base_air_power_set(player);

    if DBaseActor::at(player as usize).speed().y() <= W22_ZERO {
        let _ = call_actor_slot3(player, 0x294, IFACE_NAME_8035431C, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x8004AB80 - table slot 219 (vtable +0x374): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// The next body `0x8004AB90` tests event flag `0x24` and either eases the
/// heading through `0x800474E0` or calls actor slot `+0x448`. Slot 219 is the
/// default target of the `+0x374` probe in [`da_pl_base_execute_state_anime_play`], so on this class
/// that probe always answers `0` and the dispatch record call always runs.
///
/// # Original (untabled)
/// - Address: `0x8004AB80`, 8 B (`li r3,0`; `bclr` at `0x8004AB84`; eight zero
///   bytes up to `0x8004AB90`)
/// - Table: slot 219 of `0x803084D0`, i.e. vtable offset `+0x374`; not present
///   in `0x8032679C`
/// - Reach: `vcall(actor, 0x374)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::checkWalkNextAction()`
pub unsafe fn da_pl_base_check_walk_next_action() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x800588C0 - table slot 218 (vtable +0x370): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// Last `li r3,0` word in the mixed `0x80058850..0x800588C0` run, whose other
/// members are the bare hooks `0x80058850`, `0x80058860`, `0x80058870`,
/// `0x80058880` and `0x80058890`. The next body `0x800588D0` is
/// `li r3,0` again, and then the hooks [`da_pl_base_execute_last_all`] and [`da_pl_base_execute_last_player`] close
/// the run. The same word is also slot 218 of the `0x8032679C` method array.
///
/// # Original (untabled)
/// - Address: `0x800588C0`, 8 B (`li r3,0`; `bclr` at `0x800588C4`; eight zero
///   bytes up to `0x800588D0`)
/// - Table: slot 218 of `0x803084D0`, i.e. vtable offset `+0x370`; also slot
///   218 of `0x8032679C`
/// - Reach: `vcall(actor, 0x370)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::isWaitFrameCountMax()`
pub unsafe fn da_pl_base_is_wait_frame_count_max() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x800475E0 - table slot 220 (vtable +0x378): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// One of the wide `0x800475B0..0x80047630` run of bare hooks that several
/// slots share (slots 164-166 and 220-224 all name words in it); the run ends
/// at slot 225's real body `0x80047630`. Slot 220 is the last slot of this
/// window.
///
/// # Original (untabled)
/// - Address: `0x800475E0`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x800475F0`)
/// - Table: slot 220 of `0x803084D0`, i.e. vtable offset `+0x378`; not present
///   in `0x8032679C`
/// - Reach: `vcall(actor, 0x378)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::setWaitActionAnm(daPlBase_c::AnmBlend_e)`
pub unsafe fn da_pl_base_set_wait_action_anm() {}

// ===========================================================================
// Player-class vtable `0x803084C8`, method array `0x803084D0` (wave 244, lane E)
// ===========================================================================
//
// Continuation from slot 220 (wave 243 lane E). Walking the method array
// forward from slot 221, the next twelve slots that still lack a translated
// `fn_<addr>` body anywhere in `src` are **221, 222, 223, 224, 226, 228, 230,
// 232, 233, 234, 235, 236**. Slots 225 (`0x80047630`), 227 (`0x80047DC0`), 229
// (`0x80048630`) and 231 (`0x80048F30`) already have bodies in `game::player`.
//
// | slot | table word | vtable offset | target | extent | role |
// |---:|---|---:|---|---:|---|
// | 221 | `0x80308844` | `+0x37C` | `0x800475F0` | 4 B | empty leaf |
// | 222 | `0x80308848` | `+0x380` | `0x80047600` | 4 B | empty leaf |
// | 223 | `0x8030884C` | `+0x384` | `0x80047610` | 4 B | empty leaf |
// | 224 | `0x80308850` | `+0x388` | `0x80047620` | 4 B | empty leaf |
// | 226 | `0x80308858` | `+0x390` | `0x80047DB0` | 8 B | constant `0` answer |
// | 228 | `0x80308860` | `+0x398` | `0x8004B220` | 104 B | refresh `+0x1128`, play `Slip` |
// | 230 | `0x80308868` | `+0x3A0` | `0x80047C10` | 40 B | ground-gated `0x8035431C` |
// | 232 | `0x80308870` | `+0x3A8` | `0x8004A3E0` | 28 B | unconditional `0x8035431C` |
// | 233 | `0x80308874` | `+0x3AC` | `0x8004A7A0` | 8 B | constant `0.0f` answer |
// | 234 | `0x80308878` | `+0x3B0` | `0x800588B0` | 8 B | constant `0` answer |
// | 235 | `0x8030887C` | `+0x3B4` | `0x800588A0` | 8 B | constant `0` answer |
// | 236 | `0x80308880` | `+0x3B8` | `0x80058890` | 4 B | empty leaf |
//
// The twelve bodies measure **228 B**: five bare `bclr` hooks (20 B), three
// `li r3,0` leaves (24 B), one `lfs f1,<0.0>` leaf (8 B) and three real bodies
// (176 B, including the dead `bclr` word at `0x80047C38`).
//
// Table order is not address order. Slot 226 names `0x80047DB0`, which sits
// between the empty slots 179 (`0x80047D80`) and 180 (`0x80047DA0`) and the
// brake/idle selector [`da_pl_base_set_cancel_crouch`]; slots 230 and 232 name bodies in the
// `0x80047C10`/`0x8004A3E0` pair; slots 234-236 walk *down* from
// `0x800588B0` to `0x80058890`. The reconstruction follows the method-array
// order.
//
// None of the twelve is a `functions.tsv` row: no Ghidra export, no
// `ledger/agents/` entry, and every body carries `# Original (untabled)`.
// Extents run from the prologue to the `bclr` word (or the tail `bcctr`), and
// the zero words between neighbours are alignment padding.
//
// Sharing:
// * Slots 228 and 234-236 also appear at the same index in the second method
//   array `0x8032679C`.
// * `0x80047C10` and `0x8004A3E0` also sit at `0x803257C0` and `0x803257C8`,
//   entries 0 and 2 of a mixed pointer run that interleaves unrelated engine
//   bodies - not a same-class interface table like the `0x80325778` run.
// * `0x800475F0`-`0x80047620`, `0x80047DB0` and `0x8004A7A0` appear only in the
//   player-class array.
//
// `0x8042B878` is [`W87_ZERO_8042B878`], `0x8035431C` is
// [`IFACE_NAME_8035431C`], and the only new constant is the `Slip` state name
// table at `0x803543DC`.

/// `Slip` state name table at `0x803543DC`, played through actor slot `+0x294`
/// by [`da_pl_base_set_slip_action`].
///
/// `// inferred:` the display module's [`crate::engine::display::base_id_slip_da_pl_base_c`]
/// returns the same address as `daYoshi_c::StateID_Slip`, and the `+0x294`
/// virtual is the name-table player used by [`da_pl_base_update_cloud_move`] and
/// [`da_pl_base_execute_state_wait_jump`].
pub(crate) const E244_STATE_SLIP_803543DC: u32 = 0x8035_43DC;

// ---------------------------------------------------------------------------
// 0x800475F0 - table slot 221 (vtable +0x37C): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Second word of the five-hook tail `0x800475E0..0x80047620` that slots
/// 220-224 name; the run ends at slot 225's real body [`da_pl_base_walk_action_move`]. Slots
/// 164-166 name the earlier `0x800475B0..0x800475D0` part of the same block.
///
/// # Original (untabled)
/// - Address: `0x800475F0`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80047600`)
/// - Table: slot 221 of `0x803084D0`, i.e. vtable offset `+0x37C`
/// - Reach: `vcall(actor, 0x37C)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::setWalkActionAnm(daPlBase_c::AnmBlend_e)`
pub unsafe fn da_pl_base_set_walk_action_anm() {}

// ---------------------------------------------------------------------------
// 0x80047600 - table slot 222 (vtable +0x380): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Third word of the `0x800475E0..0x80047620` tail: it sits after slot 221's
/// [`da_pl_base_set_walk_action_anm`] and before slot 223's [`da_pl_base_walk_action_wait`], in the same
/// five-hook block that ends at [`da_pl_base_walk_action_move`].
///
/// # Original (untabled)
/// - Address: `0x80047600`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80047610`)
/// - Table: slot 222 of `0x803084D0`, i.e. vtable offset `+0x380`
/// - Reach: `vcall(actor, 0x380)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::walkActionInit_Wait(daPlBase_c::AnmBlend_e)`
pub unsafe fn da_pl_base_walk_action_init_wait() {}

// ---------------------------------------------------------------------------
// 0x80047610 - table slot 223 (vtable +0x384): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Fourth word of the `0x800475E0..0x80047620` tail, between slot 222's
/// [`da_pl_base_walk_action_init_wait`] and slot 224's [`da_pl_base_walk_action_init_move`].
///
/// # Original (untabled)
/// - Address: `0x80047610`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80047620`)
/// - Table: slot 223 of `0x803084D0`, i.e. vtable offset `+0x384`
/// - Reach: `vcall(actor, 0x384)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::walkAction_Wait()`
pub unsafe fn da_pl_base_walk_action_wait() {}

// ---------------------------------------------------------------------------
// 0x80047620 - table slot 224 (vtable +0x388): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Last `bclr` word of the `0x800475B0..0x80047620` run; the next body is slot
/// 225's real [`da_pl_base_walk_action_move`]. Slots 220-224 are the five consecutive empty
/// entries that close the run.
///
/// # Original (untabled)
/// - Address: `0x80047620`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80047630`)
/// - Table: slot 224 of `0x803084D0`, i.e. vtable offset `+0x388`
/// - Reach: `vcall(actor, 0x388)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::walkActionInit_Move(daPlBase_c::AnmBlend_e)`
pub unsafe fn da_pl_base_walk_action_init_move() {}

// ---------------------------------------------------------------------------
// 0x80047DB0 - table slot 226 (vtable +0x390): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// The word sits in the `0x80047D80..0x80047DA0` run of three empty defaults,
/// after slots 179 [`da_pl_base_initialize_state_land`] and 180 and before the brake/idle selector
/// [`da_pl_base_set_cancel_crouch`] at slot 227. The nearby slot-179 doc already names it as the
/// `li r3,0` answer that follows the empty defaults.
///
/// # Original (untabled)
/// - Address: `0x80047DB0`, 8 B (`li r3,0`; `bclr` at `0x80047DB4`; eight zero
///   bytes up to `0x80047DC0`)
/// - Table: slot 226 of `0x803084D0`, i.e. vtable offset `+0x390`; not present
///   in `0x8032679C`
/// - Reach: `vcall(actor, 0x390)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::checkCrouch()`
pub unsafe fn da_pl_base_check_crouch() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x8004B220 - table slot 228 (vtable +0x398): refresh +0x1128, play Slip
// ---------------------------------------------------------------------------

/// Refreshes the cached ground height at `+0x1128` and plays the `Slip` state.
///
/// The height query is the same pair used by [`da_pl_base_execute_state_slip`] and the
/// `0x0040_0000` branch of [`da_pl_base_check_bg_cross`]: the animation controller at
/// `+0x1EC` answers through [`crate::game::stage::d_bc_get_saka_angle`], with the low
/// byte of the truncated horizontal speed `+0x10C` as the "invert" argument,
/// and the signed answer is cached as the halfword at `+0x1128` (the field
/// [`da_pl_base_check_bg_cross`] rotates into `+0x112A` every frame). The body then plays the
/// `Slip` name table `0x803543DC` on actor slot `+0x294`.
///
/// The speed is converted with the CodeWarrior `fctiwz` idiom: the integer is
/// spilled as a double at `r1+8`, only its low word is reloaded from `r1+0xC`,
/// and `rlwinm r4,r4,0,24,31` keeps the low byte.
///
/// This is the body the `+0x398` virtual names: [`da_pl_base_check_slip`] and
/// [`da_pl_base_check_crouch_slip`] call it on their accepted path (their docs call that path
/// the fast-animation path; the body itself is a height refresh plus the
/// `Slip` state).
///
/// # Original (untabled)
/// - Address: `0x8004B220`, 104 B (prologue `0x8004B220`; `bclr` at
///   `0x8004B284`; eight zero bytes up to `0x8004B290`)
/// - Table: slot 228 of `0x803084D0`, i.e. vtable offset `+0x398`; also slot
///   228 of `0x8032679C`
/// - Reach: `vcall(actor, 0x398)`
/// - Not in `functions.tsv`; no Ghidra export
/// - Evidence: `work/dol/main.elf` raw image (disassembly in
///   `work/wave244/laneE_dis.txt`)
///
/// # Arguments
/// - `player`: gameplay player object. Reads `+0x10C` (speed), `+0x1EC`
///   (animation controller), `+0x60` (vtable); writes `+0x1128`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the halfword at `+0x1128`, calls
/// [`crate::game::stage::d_bc_get_saka_angle`] and actor slot `+0x294`.
///
/// # Safety
/// `player + 0x1EC` must be a readable animation controller and `player + 0x60`
/// a live vtable whose `+0x294` entry accepts three arguments.
///
/// # Confidence
/// high - the conversion sequence, both offsets and the name table were read
/// from the raw words.
///
/// Symbol: `daPlBase_c::setSlipAction()`
pub unsafe fn da_pl_base_set_slip_action(player: usize) {
    // observed 0x8004B234..0x8004B248: `lfs f0,0x10c(r3)`;
    // `addi r3,r3,0x1ec`; `fctiwz f0,f0`; `stfd`; `lwz r4,0xc(r1)`;
    // `rlwinm r4,r4,0,24,31`.
    let invert = (DBaseActor::at(player as usize).forward_speed() as i32) as u32 & 0xFF;
    let height = crate::game::stage::d_bc_get_saka_angle(player + ACTOR_ANIM, invert);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1128(height as u16);
    // observed 0x8004B254..0x8004B270: r4 = 0x803543DC, r5 = 0,
    // `lwz r12,0x60(r31)`; `lwz r12,0x294(r12)`; `bcctr`.
    let _ = call_actor_slot3(player, 0x294, E244_STATE_SLIP_803543DC, 0);
}

// ---------------------------------------------------------------------------
// 0x80047C10 - table slot 230 (vtable +0x3A0): ground-gated animation
// ---------------------------------------------------------------------------

/// Plays the `0x8035431C` animation when the ground bit of `+0x10D4` is set.
///
/// The predicate is `rlwinm. r0,r0,0,31,31` on `+0x10D4`, i.e. bit 0, the
/// ground-state bit that [`da_pl_base_execute_state_slip`] also tests before deriving an angle
/// from the animation height. With the bit clear the body is a bare `bclr`;
/// with it set the `+0x294` slot receives the `0x8035431C` name and `0`.
/// Slot `+0x3A0` is one of the two virtuals [`da_pl_base_set_hide_not_goal_player`] calls after
/// clearing the motion rates.
///
/// # Original (untabled)
/// - Address: `0x80047C10`, 40 B (`lwz` at `0x80047C10`; conditional `bclr`
///   at `0x80047C18`; tail `bcctr` at `0x80047C34`; the trailing `bclr` at
///   `0x80047C38` is a dead return word, and four zero bytes follow up to
///   `0x80047C40`)
/// - Table: slot 230 of `0x803084D0`, i.e. vtable offset `+0x3A0`; also the
///   pointer word at `0x803257C0`
/// - Reach: `vcall(actor, 0x3A0)`
/// - Not in `functions.tsv`; no Ghidra export
/// - Evidence: `work/dol/main.elf` raw image (disassembly in
///   `work/wave244/laneE_dis.txt`)
///
/// # Arguments
/// - `player`: gameplay player object. Reads `+0x10D4` (flags) and `+0x60`
///   (vtable).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// On the raised-bit path, calls actor slot `+0x294`.
///
/// # Safety
/// `player + 0x60` must hold a live vtable whose `+0x294` entry accepts three
/// arguments.
///
/// # Confidence
/// high - the mask, the branch and the name argument were read from the raw
/// words.
///
/// Symbol: `daPlBase_c::setFallAction()`
pub unsafe fn da_pl_base_set_fall_action(player: usize) {
    // observed 0x80047C10..0x80047C18: `lwz r0,0x10d4(r3)`;
    // `rlwinm. r0,r0,0,31,31`; `bclr 4,2`.
    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1) == 0 {
        return;
    }
    // observed 0x80047C1C..0x80047C34: r4 = 0x8035431C, r5 = 0,
    // `lwz r12,0x60(r3)`; `lwz r12,0x294(r12)`; `bcctr`.
    let _ = call_actor_slot3(player, 0x294, IFACE_NAME_8035431C, 0);
}

// ---------------------------------------------------------------------------
// 0x8004A3E0 - table slot 232 (vtable +0x3A8): unconditional animation
// ---------------------------------------------------------------------------

/// Plays the `0x8035431C` animation unconditionally.
///
/// The gate-free twin of [`da_pl_base_set_fall_action`]: no flag load and no branch, only the
/// `+0x294` name call with `0x8035431C` and `0`. The body sits directly after
/// the epilogue of [`da_pl_base_update_cloud_move`] at `0x8004A3FC`, and the same pointer appears
/// at `0x803257C8`, two entries after [`da_pl_base_set_fall_action`] in that mixed run.
///
/// # Original (untabled)
/// - Address: `0x8004A3E0`, 28 B (`lwz r12,0x60(r3)` at `0x8004A3E0`; tail
///   `bcctr` at `0x8004A3F8`; four zero bytes up to `0x8004A400`)
/// - Table: slot 232 of `0x803084D0`, i.e. vtable offset `+0x3A8`; also the
///   pointer word at `0x803257C8`
/// - Reach: `vcall(actor, 0x3A8)`
/// - Not in `functions.tsv`; no Ghidra export
/// - Evidence: `work/dol/main.elf` raw image (disassembly in
///   `work/wave244/laneE_dis.txt`)
///
/// # Arguments
/// - `player`: gameplay player object. Reads `+0x60` (vtable).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls actor slot `+0x294`.
///
/// # Safety
/// `player + 0x60` must hold a live vtable whose `+0x294` entry accepts three
/// arguments.
///
/// # Confidence
/// high - the name argument and slot id are literal.
///
/// Symbol: `daPlBase_c::releaseFunsuiAction()`
pub unsafe fn da_pl_base_release_funsui_action(player: usize) {
    // observed 0x8004A3E0..0x8004A3F8: r4 = 0x8035431C, r5 = 0,
    // `lwz r12,0x60(r3)`; `lwz r12,0x294(r12)`; `bcctr`.
    let _ = call_actor_slot3(player, 0x294, IFACE_NAME_8035431C, 0);
}

// ---------------------------------------------------------------------------
// 0x8004A7A0 - table slot 233 (vtable +0x3AC): constant 0.0f answer
// ---------------------------------------------------------------------------

/// Always answers `0.0f` (`lfs f1,<0x8042B878>`).
///
/// The float twin of [`da_pl_base_check_crouch`]: a constant-answer leaf used as the
/// default `+0x3AC` virtual. [`da_pl_base_update_cloud_move`] calls that slot through
/// `call_actor_slot_f32_ret` and overwrites the answer with `0.0` on every
/// path, which this body makes unconditional.
///
/// # Original (untabled)
/// - Address: `0x8004A7A0`, 8 B (`lfs f1,r2-0x7808`; `bclr` at `0x8004A7A4`;
///   eight zero bytes up to `0x8004A7B0`)
/// - Table: slot 233 of `0x803084D0`, i.e. vtable offset `+0x3AC`; not present
///   in `0x8032679C`
/// - Reach: `vcall_f32(actor, 0x3AC)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Always `0.0f` - the `r2 - 0x7808` slot with `r2 = 0x80433080` is
/// [`W87_ZERO_8042B878`].
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the SDA displacement resolves to the module's known zero constant.
///
/// Symbol: `daPlBase_c::getCloudOffsetY()`
pub unsafe fn da_pl_base_get_cloud_offset_y() -> f32 {
    W87_ZERO_8042B878
}

// ---------------------------------------------------------------------------
// 0x800588B0 - table slot 234 (vtable +0x3B0): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// First of the three consecutive `li r3,0` words slots 234-236 name in the
/// descending run `0x800588B0 -> 0x80058890`. The block also holds the bare
/// hooks `0x80058880`, `0x80058890` and, after slot 218's
/// [`da_pl_base_is_wait_frame_count_max`], the fourth `li r3,0` at `0x800588D0`.
///
/// # Original (untabled)
/// - Address: `0x800588B0`, 8 B (`li r3,0`; `bclr` at `0x800588B4`; eight zero
///   bytes up to `0x800588C0`)
/// - Table: slot 234 of `0x803084D0`, i.e. vtable offset `+0x3B0`; also slot
///   234 of `0x8032679C`
/// - Reach: `vcall(actor, 0x3B0)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::setRideJrCrown(const dActor_c*)`
pub unsafe fn da_pl_base_set_ride_jr_crown() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x800588A0 - table slot 235 (vtable +0x3B4): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// Second of the three descending `li r3,0` words slots 234-236 name; it sits
/// between [`da_pl_base_set_ride_jr_crown`] and the `bclr` hook [`da_pl_base_set_ride_jr_crown_mtx`].
///
/// # Original (untabled)
/// - Address: `0x800588A0`, 8 B (`li r3,0`; `bclr` at `0x800588A4`; eight zero
///   bytes up to `0x800588B0`)
/// - Table: slot 235 of `0x803084D0`, i.e. vtable offset `+0x3B4`; also slot
///   235 of `0x8032679C`
/// - Reach: `vcall(actor, 0x3B4)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::isRideJrCrownOwn(const dActor_c*)`
pub unsafe fn da_pl_base_is_ride_jr_crown_own() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x80058890 - table slot 236 (vtable +0x3B8): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Last of the three descending words slots 234-236 name: after the two
/// constant-`0` leaves [`da_pl_base_set_ride_jr_crown`] and [`da_pl_base_is_ride_jr_crown_own`], this `bclr` closes
/// the block that also contains `0x80058880` and, after slot 218, the fourth
/// `li r3,0` at `0x800588D0`.
///
/// # Original (untabled)
/// - Address: `0x80058890`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x800588A0`)
/// - Table: slot 236 of `0x803084D0`, i.e. vtable offset `+0x3B8`; also slot
///   236 of `0x8032679C`
/// - Reach: `vcall(actor, 0x3B8)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::setRideJrCrownMtx(const mMtx_c*)`
pub unsafe fn da_pl_base_set_ride_jr_crown_mtx() {}

// ===========================================================================
// Player-class vtable `0x803084C8`, method array `0x803084D0` (wave 245, lane E)
// ===========================================================================
//
// Continuation from slot 236 (wave 244 lane E), which ended on the descending
// `0x800588B0 -> 0x80058890` run. Walking the method array forward from slot
// 237, the next twelve slots that still lack a translated `fn_<addr>` body
// anywhere in `src` are **237-248**; none of them is already covered, so this
// window is unbroken.
//
// | slot | table word | vtable offset | target | extent | role |
// |---:|---|---:|---|---:|---|
// | 237 | `0x80308884` | `+0x3BC` | `0x80058880` | 4 B | empty leaf |
// | 238 | `0x80308888` | `+0x3C0` | `0x80049D60` | 8 B | constant `0` answer |
// | 239 | `0x8030888C` | `+0x3C4` | `0x80049040` | 8 B | `+0x1068` word getter |
// | 240 | `0x80308890` | `+0x3C8` | `0x80048B90` | 8 B | constant `0` answer |
// | 241 | `0x80308894` | `+0x3CC` | `0x80053DE0` | 8 B | constant `0` answer |
// | 242 | `0x80308898` | `+0x3D0` | `0x80056C20` | 8 B | constant `0` answer |
// | 243 | `0x8030889C` | `+0x3D4` | `0x80022170` | 8 B | `+0x1070` word getter |
// | 244 | `0x803088A0` | `+0x3D8` | `0x80058190` | 4 B | empty leaf |
// | 245 | `0x803088A4` | `+0x3DC` | `0x80051360` | 4 B | empty leaf |
// | 246 | `0x803088A8` | `+0x3E0` | `0x80058870` | 4 B | empty leaf |
// | 247 | `0x803088AC` | `+0x3E4` | `0x800581D0` | 12 B | clear counter byte `+0x1081` |
// | 248 | `0x803088B0` | `+0x3E8` | `0x8002D970` | 12 B | signed counter byte `+0x1081` |
//
// The twelve bodies measure **88 B**: four bare `bclr` hooks (16 B), four
// `li r3,0` leaves (32 B), two `lwz r3,<offset>(r3)` getters (16 B), one
// counter-byte clear (12 B) and one signed counter-byte load (12 B).
//
// Table order is not address order. Slot 237's `0x80058880` closes the mixed
// `0x80058850..0x800588F0` run, the same run slot 218 named. Slot 239 sits at
// the head of the `0x80049050` body block; slot 240 precedes `0x80048BA0`,
// which stores the `+0x102` halfword; slot 241 precedes `0x80053DF0`; slot 242
// precedes the `+0x1014` bit setter `0x80056C30`; slot 245 precedes
// `0x80051370`, which clears the action bits 101/102/104-110/126. Slot 243
// names `0x80022170`, far earlier in text than its neighbours.
//
// Slots 244, 247 and 248 name members of the three-byte counter block at
// `+0x1080..+0x1083`. [`da_pl_base_clear_tread_count`]/[`da_pl_base_calc_tread_count`] and
// [`da_pl_base_clear_combo_count`]/[`da_pl_base_calc_combo_count`] are the clear/bump pairs for `+0x1080` and
// `+0x1082`; slot 247 clears `+0x1081` and slot 248 reads it sign-extended.
// The bump for `+0x1081` is `0x800581E0` (slot 249, still uncovered) and gates
// its increment on `vcall(actor, 0x3D4)` answering nonzero - that is slot 243's
// [`get_unk_1070_80022170`], the `+0x1070` word getter used elsewhere as the "reached the
// limit" flag.
//
// # Sharing
// - slots 237, 239, 240, 241 and 242 also appear at the same index in the
//   second method array `0x8032679C`;
// - slots 238, 244, 245 and 246 appear only in `0x803084D0`;
// - `0x80022170`, `0x800581D0` and `0x8002D970` also sit at `0x803257F4`,
//   `0x80325804` and `0x80325808`, the mixed pointer run that interleaves the
//   counter and other engine bodies (its `0x8032580C` entry is the `+0x1081`
//   bump `0x800581E0`).
//
// All twelve are untabled: no `functions.tsv` row, no Ghidra export and no
// ledger entry. Evidence is the raw image disassembly in
// `work/wave245/laneE_dis.txt`.

// ---------------------------------------------------------------------------
// 0x80058880 - table slot 237 (vtable +0x3BC): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Last word of the descending `0x80058890 -> 0x80058880` pair that slot 236
/// opened, and one of the five bare hooks in the mixed
/// `0x80058850..0x800588F0` run (slots 218-246 name its members).
///
/// # Original (untabled)
/// - Address: `0x80058880`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80058890`)
/// - Table: slot 237 of `0x803084D0`, i.e. vtable offset `+0x3BC`; also slot
///   237 of `0x8032679C`
/// - Reach: `vcall(actor, 0x3BC)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::setRideJrCrownAnm(int)`
pub unsafe fn da_pl_base_set_ride_jr_crown_anm() {}

// ---------------------------------------------------------------------------
// 0x80049D60 - table slot 238 (vtable +0x3C0): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// It sits immediately before the `0x80049D70` body, which resolves the
/// animation controller through `0x80162D00` and refreshes `+0xAC..+0xB4` from
/// it; the default answer belongs to the virtual, not to that body.
///
/// # Original (untabled)
/// - Address: `0x80049D60`, 8 B (`li r3,0`; `bclr` at `0x80049D64`; eight zero
///   bytes up to `0x80049D70`)
/// - Table: slot 238 of `0x803084D0`, i.e. vtable offset `+0x3C0`; not present
///   in `0x8032679C`
/// - Reach: `vcall(actor, 0x3C0)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::getHeadTopPosP()`
pub unsafe fn da_pl_base_get_head_top_pos_p() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x80049040 - table slot 239 (vtable +0x3C4): +0x1068 word getter
// ---------------------------------------------------------------------------

/// Returns the word at `+0x1068`.
///
/// A plain field getter: one `lwz r3,0x1068(r3)` and the return. It heads the
/// real body `0x80049050`, which seeds `+0x14A4`/`+0x14A8`, drives the
/// `0x80370DA0` interface through its `+0x5C` slot, bumps the action bits and
/// overwrites `+0x114`/`+0x118`/`+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80049040`, 8 B (`lwz r3,r3+0x1068`; `bclr` at `0x80049044`;
///   eight zero bytes up to `0x80049050`)
/// - Table: slot 239 of `0x803084D0`, i.e. vtable offset `+0x3C4`; also slot
///   239 of `0x8032679C`
/// - Reach: `vcall(actor, 0x3C4)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `player`: gameplay player object; only `+0x1068` is read.
///
/// # Returns
/// The word stored at `+0x1068`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `player + 0x1068` must be readable.
///
/// # Confidence
/// high - the load and its literal offset are explicit.
///
/// Symbol: `daPlBase_c::getGravityData()`
pub unsafe fn da_pl_base_get_gravity_data(player: usize) -> u32 {
    crate::game::layouts::DaPlBase::at(player as usize).unk_1068()
}

// ---------------------------------------------------------------------------
// 0x80048B90 - table slot 240 (vtable +0x3C8): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// The default answer in front of `0x80048BA0`, the body that queries the
/// actor's `+0x444` virtual, stores its answer in the `+0x102` halfword and
/// plays `0x8035425C` on slot `+0x294`.
///
/// # Original (untabled)
/// - Address: `0x80048B90`, 8 B (`li r3,0`; `bclr` at `0x80048B94`; eight zero
///   bytes up to `0x80048BA0`)
/// - Table: slot 240 of `0x803084D0`, i.e. vtable offset `+0x3C8`; also slot
///   240 of `0x8032679C`
/// - Reach: `vcall(actor, 0x3C8)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
pub unsafe fn return_0_80048b90() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x80053DE0 - table slot 241 (vtable +0x3CC): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// Default answer in front of `0x80053DF0`, the body that tests action bit 58,
/// clamps the `+0xEC` float against `0.0f` and then calls actor slot
/// `+0x108`.
///
/// # Original (untabled)
/// - Address: `0x80053DE0`, 8 B (`li r3,0`; `bclr` at `0x80053DE4`; eight zero
///   bytes up to `0x80053DF0`)
/// - Table: slot 241 of `0x803084D0`, i.e. vtable offset `+0x3CC`; also slot
///   241 of `0x8032679C`
/// - Reach: `vcall(actor, 0x3CC)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::isLiftUp()`
pub unsafe fn da_pl_base_is_lift_up() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x80056C20 - table slot 242 (vtable +0x3D0): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// Followed by `0x80056C30`, the `srawi`/`rlwinm` action-index helper that
/// recomputes and stores one bit of the `+0x1014` word. The default body and
/// that helper are separate functions.
///
/// # Original (untabled)
/// - Address: `0x80056C20`, 8 B (`li r3,0`; `bclr` at `0x80056C24`; eight zero
///   bytes up to `0x80056C30`)
/// - Table: slot 242 of `0x803084D0`, i.e. vtable offset `+0x3D0`; also slot
///   242 of `0x8032679C`
/// - Reach: `vcall(actor, 0x3D0)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::isLiftUpExceptMame()`
pub unsafe fn da_pl_base_is_lift_up_except_mame() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x80022170 - table slot 243 (vtable +0x3D4): +0x1070 word getter
// ---------------------------------------------------------------------------

/// Returns the word at `+0x1070`.
///
/// The slot is a gate, not a pure accessor: the uncovered `+0x1081` bump
/// `0x800581E0` (slot 249) calls `vcall(actor, 0x3D4)` and only increments the
/// counter when the answer is nonzero. The same `+0x1070` word is the per-slot
/// state word that [`da_py_mng_stop_star_bgm`] tests as "at least `60`".
///
/// # Original (untabled)
/// - Address: `0x80022170`, 8 B (`lwz r3,r3+0x1070`; `bclr` at `0x80022174`;
///   eight zero bytes up to `0x80022180`)
/// - Table: slot 243 of `0x803084D0`, i.e. vtable offset `+0x3D4`; also the
///   mixed pointer run entry `0x803257F4`
/// - Reach: `vcall(actor, 0x3D4)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `player`: gameplay player object; only `+0x1070` is read.
///
/// # Returns
/// The word stored at `+0x1070`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `player + 0x1070` must be readable.
///
/// # Confidence
/// high - the load and its literal offset are explicit.
pub unsafe fn get_unk_1070_80022170(player: usize) -> u32 {
    crate::game::layouts::DaPlBase::at(player as usize).unk_1070()
}

// ---------------------------------------------------------------------------
// 0x80058190 - table slot 244 (vtable +0x3D8): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Sits at the head of the three-byte counter block, immediately before
/// [`da_pl_base_clear_tread_count`] (clear `+0x1080`) and the rest of the `+0x1080..+0x1083`
/// clear/bump quad. Slot 244 is the only slot that names it.
///
/// # Original (untabled)
/// - Address: `0x80058190`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x800581A0`)
/// - Table: slot 244 of `0x803084D0`, i.e. vtable offset `+0x3D8`; not present
///   in `0x8032679C`
/// - Reach: `vcall(actor, 0x3D8)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::setStar(daPlBase_c::StarSet_e, int)`
pub unsafe fn da_pl_base_set_star() {}

// ---------------------------------------------------------------------------
// 0x80051360 - table slot 245 (vtable +0x3DC): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Directly before `0x80051370`, which clears action bits 101, 102, 104-106,
/// 108-110 and 126 through `0x80056CB0`. The hook itself does nothing.
///
/// # Original (untabled)
/// - Address: `0x80051360`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80051370`)
/// - Table: slot 245 of `0x803084D0`, i.e. vtable offset `+0x3DC`; not present
///   in `0x8032679C`
/// - Reach: `vcall(actor, 0x3DC)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::endStar()`
pub unsafe fn da_pl_base_end_star() {}

// ---------------------------------------------------------------------------
// 0x80058870 - table slot 246 (vtable +0x3E0): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Second word of the mixed `0x80058850..0x800588F0` run after slot 218's
/// `0x800588C0`; its neighbours `0x80058880` (slot 237), `0x80058890` (slot
/// 236) and `0x800588E0`/`0x800588F0` are hooks as well, while
/// `0x800588A0..0x800588D0` are `li r3,0` answers.
///
/// # Original (untabled)
/// - Address: `0x80058870`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80058880`)
/// - Table: slot 246 of `0x803084D0`, i.e. vtable offset `+0x3E0`; not present
///   in `0x8032679C`
/// - Reach: `vcall(actor, 0x3E0)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::setVirusStar(daPlBase_c*)`
pub unsafe fn da_pl_base_set_virus_star() {}

// ---------------------------------------------------------------------------
// 0x800581D0 - table slot 247 (vtable +0x3E4): clear counter byte +0x1081
// ---------------------------------------------------------------------------

/// Stores zero in the counter byte at `+0x1081`.
///
/// The `+0x1081` twin of [`da_pl_base_clear_tread_count`] and [`da_pl_base_clear_combo_count`] (which clear
/// `+0x1080` and `+0x1082`). Its bump partner is `0x800581E0` (slot 249,
/// uncovered), which increments the byte only while `vcall(actor, 0x3D4)` -
/// [`get_unk_1070_80022170`] - answers nonzero, and the byte is read back by
/// [`get_field_1081_8002d970`] (slot 248).
///
/// # Original (untabled)
/// - Address: `0x800581D0`, 12 B (`li r0,0`; `stb r0,0x1081(r3)`; `bclr` at
///   `0x800581D8`; four zero bytes up to `0x800581E0`)
/// - Table: slot 247 of `0x803084D0`, i.e. vtable offset `+0x3E4`; also the
///   mixed pointer run entry `0x80325804`
/// - Reach: `vcall(actor, 0x3E4)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one byte at `+0x1081`.
///
/// # Safety
/// `player` must be writable through `+0x1081`.
///
/// # Confidence
/// high - a single byte store at a literal offset.
///
/// Symbol: `daPlBase_c::clearStarCount()`
pub unsafe fn da_pl_base_clear_star_count(player: usize) {
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1081(0);
}

// ---------------------------------------------------------------------------
// 0x8002D970 - table slot 248 (vtable +0x3E8): signed counter byte +0x1081
// ---------------------------------------------------------------------------

/// Returns the byte at `+0x1081`, sign-extended.
///
/// The `lbz`/`extsb` pair is the same sign-extension idiom as
/// [`da_pl_base_calc_tread_count`]'s compare; the caller sees a signed `i32`. Slot 247
/// [`da_pl_base_clear_star_count`] clears the byte and `0x800581E0` (slot 249, uncovered)
/// increments it behind the `+0x3D4` gate.
///
/// # Original (untabled)
/// - Address: `0x8002D970`, 12 B (`lbz r0,0x1081(r3)`; `extsb r3,r0`;
///   `bclr` at `0x8002D978`; four zero bytes up to `0x8002D980`)
/// - Table: slot 248 of `0x803084D0`, i.e. vtable offset `+0x3E8`; also the
///   mixed pointer run entry `0x80325808`
/// - Reach: `vcall(actor, 0x3E8)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `player`: gameplay player object; only `+0x1081` is read.
///
/// # Returns
/// The `+0x1081` byte as a signed 32-bit integer.
///
/// # Side effects
/// None.
///
/// # Safety
/// `player + 0x1081` must be readable.
///
/// # Confidence
/// high - the byte load and the explicit `extsb` are literal.
pub unsafe fn get_field_1081_8002d970(player: usize) -> i32 {
    crate::game::layouts::DaPlBase::at(player as usize).unk_1081() as i8 as i32
}

// ===========================================================================
// Player-class vtable `0x803084C8`, method array `0x803084D0` (wave 246, lane E)
// ===========================================================================
//
// Continuation from slot 248 (wave 245 lane E). The next slot in the array,
// 249, is already covered by `game::worldmap` as [`da_pl_base_calc_star_count`], the `+0x1081`
// counter bump; after it the twelve slots that still lack a translated
// `fn_<addr>` body anywhere in `src` are **250-261**, an unbroken run. The
// slot after the run, 262 (`0x80048C70`), is covered again.
//
// | slot | table word | vtable offset | target | extent | role |
// |---:|---|---:|---|---:|---|
// | 250 | `0x803088B8` | `+0x3F0` | `0x80057B30` | 8 B | constant `0` answer |
// | 251 | `0x803088BC` | `+0x3F4` | `0x80057B40` | 8 B | constant `0` answer |
// | 252 | `0x803088C0` | `+0x3F8` | `0x80057B50` | 8 B | constant `0` answer |
// | 253 | `0x803088C4` | `+0x3FC` | `0x80057B70` | 8 B | constant `0` answer |
// | 254 | `0x803088C8` | `+0x400` | `0x80057B80` | 8 B | constant `0` answer |
// | 255 | `0x803088CC` | `+0x404` | `0x80057B90` | 148 B | enter WaitJump if undamaged |
// | 256 | `0x803088D0` | `+0x408` | `0x80048C30` | 8 B | constant `0` answer |
// | 257 | `0x803088D4` | `+0x40C` | `0x80051350` | 4 B | empty leaf |
// | 258 | `0x803088D8` | `+0x410` | `0x80057C30` | 76 B | set flag `0xAC`, bump `+0x1084` |
// | 259 | `0x803088DC` | `+0x414` | `0x8004C990` | 208 B | terrain/state-selected effect |
// | 260 | `0x803088E0` | `+0x418` | `0x80058860` | 4 B | empty leaf |
// | 261 | `0x803088E4` | `+0x41C` | `0x80058850` | 4 B | empty leaf |
//
// The twelve bodies measure **492 B**: five `li r3,0` leaves (40 B), three bare
// `bclr` hooks (12 B), the 148-byte WaitJump entry, the 76-byte `+0x1084`
// counter bump and the 208-byte effect emitter.
//
// Table order is not address order. Slots 250-254 name the descending group
// `0x80057B80 -> 0x80057B30` (a five-entry run of default answers, four bytes
// of padding apart in the 16-byte-aligned blocks), and slot 255 starts the real
// body `0x80057B90`, immediately before the `+0x1084`/`+0x1088` word pair's
// `0x80057C30`/`0x80057C80`/`0x80057CC0` trio. Slots 257, 260 and 261 are bare
// hooks: `0x80051350` directly precedes the action-bit clearing body
// `0x80051370`, and `0x80058850`/`0x80058860` complete the mixed
// `0x80058850..0x800588F0` run whose members slots 52, 53, 75, 218, 234-237
// and 246 already named - with these two hooks every member of that run now
// has a body. Slot 256 is the last `li r3,0` leaf before the `0x80048C40`
// action-report body, and slot 259 names `0x8004C990`, far earlier in text.
//
// # Sharing
// - slots 250-254, 256, 257, 260 and 261 appear only in `0x803084D0`;
// - slots 255 and 258 also appear at the same index in the second method array
//   `0x8032679C`;
// - `0x80057B90` is also the mixed pointer run entry `0x80325824`, and
//   `0x8004C990` the entry `0x80325834`;
// - the two other image hits for `0x80057C30`, at `0x8016D230` and
//   `0x8016D780`, are not pointers: both are the instruction word
//   `lwz r0,0x7C30(r5)` inside the duplicated `0x8016D1F0`/`0x8016D740`
//   trampolines, and decode as code.
//
// All twelve are untabled: no `functions.csv` row, no Ghidra export and no
// ledger entry. Evidence is the raw image disassembly in
// `work/wave246/laneE_dis.txt`.

// ---------------------------------------------------------------------------
// Wave-246 lane-E constants
// ---------------------------------------------------------------------------

/// The `WaitJump` state descriptor at `0x8035465C`: the `+0x294` virtual
/// argument that [`da_pl_base_set_wait_jump`] passes to switch the actor out of its current
/// state. It is the eighteenth gameplay descriptor registered by
/// [`sinit_d_a_player_base_cpp`].
pub(crate) const E246_WAITJUMP_DESCRIPTOR_8035465C: usize = 0x8035_465C;

/// BSS word table at `0x80354690`, thirteen per-state effect ids, lazily
/// filled by [`da_pl_base_set_land_se`] on its first call and indexed by the action state
/// `+0x111C`.
pub(crate) const E246_EFFECT_TABLE_80354690: usize = 0x8035_4690;

/// SDA byte at `0x80429C88` (`r13 - 0x59F8`): "the table at
/// [`E246_EFFECT_TABLE_80354690`] has been initialised".
pub(crate) const E246_EFFECT_TABLE_READY_80429C88: usize = 0x8042_9C88;

/// The thirteen effect ids [`da_pl_base_set_land_se`] stores, in table order, before
/// reading `table[+0x111C]`. `// inferred:` they are the effect played for
/// action states `0..=12`; the ids themselves are observed.
pub(crate) const E246_ACTION_EFFECTS: [u32; 13] = [
    248, 252, 249, 248, 247, 253, 256, 254, 255, 249, 248, 250, 248,
];

// ---------------------------------------------------------------------------
// 0x80057B30 - table slot 250 (vtable +0x3F0): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// Last of the five defaults that sit just above the real `0x80057B90` body;
/// the four bytes of padding after it are followed by `0x80057B40`, so the
/// table's descending copy of this run names five separate 8-byte leaves.
///
/// # Original (untabled)
/// - Address: `0x80057B30`, 8 B (`li r3,0`; `bclr` at `0x80057B34`; eight zero
///   bytes up to `0x80057B40`)
/// - Table: slot 250 of `0x803084D0`, i.e. vtable offset `+0x3F0`; not present
///   in `0x8032679C`
/// - Reach: `vcall(actor, 0x3F0)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::isNoDamage()`
pub unsafe fn da_pl_base_is_no_damage() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x80057B40 - table slot 251 (vtable +0x3F4): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// One of the five default answers at `0x80057B30..0x80057B90`; the real body
/// of this virtual family starts at `0x80057B90` (slot 255).
///
/// # Original (untabled)
/// - Address: `0x80057B40`, 8 B (`li r3,0`; `bclr` at `0x80057B44`; eight zero
///   bytes up to `0x80057B50`)
/// - Table: slot 251 of `0x803084D0`, i.e. vtable offset `+0x3F4`; not present
///   in `0x8032679C`
/// - Reach: `vcall(actor, 0x3F4)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::setDamage(dActor_c*, daPlBase_c::DamageType_e)`
pub unsafe fn da_pl_base_set_damage() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x80057B50 - table slot 252 (vtable +0x3F8): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// Third of the five default answers above `0x80057B90`.
///
/// # Original (untabled)
/// - Address: `0x80057B50`, 8 B (`li r3,0`; `bclr` at `0x80057B54`; eight zero
///   bytes up to `0x80057B60`)
/// - Table: slot 252 of `0x803084D0`, i.e. vtable offset `+0x3F8`; not present
///   in `0x8032679C`
/// - Reach: `vcall(actor, 0x3F8)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::setForcedDamage(dActor_c*, daPlBase_c::DamageType_e)`
pub unsafe fn da_pl_base_set_forced_damage() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x80057B70 - table slot 253 (vtable +0x3FC): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// Fourth of the five default answers. `0x80057B60` is a sixth copy of the same
/// leaf that the vtable names only at slot 274, so this 16-byte-aligned group
/// is six literals, not five.
///
/// # Original (untabled)
/// - Address: `0x80057B70`, 8 B (`li r3,0`; `bclr` at `0x80057B74`; eight zero
///   bytes up to `0x80057B80`)
/// - Table: slot 253 of `0x803084D0`, i.e. vtable offset `+0x3FC`; not present
///   in `0x8032679C`
/// - Reach: `vcall(actor, 0x3FC)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
pub unsafe fn return_0_80057b70() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x80057B80 - table slot 254 (vtable +0x400): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// Fifth and last default answer before the `0x80057B90` body, and the only
/// member of the run that sits flush against it.
///
/// # Original (untabled)
/// - Address: `0x80057B80`, 8 B (`li r3,0`; `bclr` at `0x80057B84`; eight zero
///   bytes up to `0x80057B90`)
/// - Table: slot 254 of `0x803084D0`, i.e. vtable offset `+0x400`; not present
///   in `0x8032679C`
/// - Reach: `vcall(actor, 0x400)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
pub unsafe fn return_0_80057b80() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x80057B90 - table slot 255 (vtable +0x404): enter the WaitJump state
// ---------------------------------------------------------------------------

/// Switches the actor into `WaitJump` when it is neither damaged nor flagged.
///
/// The gate is two tests, both of which must be clear:
/// * [`da_pl_base_is_demo`] - the three primary damage modes `1`, `2` and `3`;
/// * event flag `4`, through [`da_pl_base_is_status`].
///
/// On the accepted path it zeroes the horizontal speed `+0x10C`, stores the
/// incoming float in `+0xEC` (the vertical/landing speed field), and calls the
/// actor's `+0x294` state slot with the `WaitJump` descriptor
/// [`E246_WAITJUMP_DESCRIPTOR_8035465C`] and mode `0`. The answer is then `1`;
/// both rejected paths answer `0`.
///
/// Unlike the five defaults above it, this body really uses its receiver and
/// its `f1`, so the vtable slot takes `(actor, f32) -> u32`.
///
/// # Original (untabled)
/// - Address: `0x80057B90`, 148 B (`stwu r1,-0x20`; `mfspr r0,LR`; the
///   `f31`/`psq_st`/`r31` save block; the two gates; `stfs` at `+0x10C` and
///   `+0xEC`; `lwz r12,0x60(r3)` + `lwz r12,0x294(r12)` + `bcctr`; `li r3,1`;
///   restore and `bclr` at `0x80057C20`; nothing but zero words up to
///   `0x80057C30`)
/// - Table: slot 255 of `0x803084D0`, i.e. vtable offset `+0x404`; also slot
///   255 of `0x8032679C` and the mixed run entry `0x80325824`
/// - Reach: `vcall(actor, 0x404, f32)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `player`: gameplay player object; `+0x10C` (speed) and `+0xEC` (vertical
///   speed) are written, `+0x60` is the class vtable.
/// - `speed`: the float stored in `+0xEC` before the state switch.
///
/// # Returns
/// `1` after the state switch, `0` when the actor is damaged or flag `4` is
/// set.
///
/// # Side effects
/// Writes `+0x10C` and `+0xEC`; calls [`da_pl_base_is_demo`], [`da_pl_base_is_status`] and the
/// actor's `+0x294` virtual, which swaps the state descriptor and its
/// animation.
///
/// # Safety
/// `player + 0x60` must hold a live vtable whose `+0x294` slot accepts
/// `(descriptor, 0)`, and `player + 0xEC` must be writable.
///
/// # Confidence
/// high - both gates, both stores, the descriptor address and the
/// `li r3,1` return are literal in the disassembly.
///
/// Symbol: `daPlBase_c::setWaitJump(float)`
pub unsafe fn da_pl_base_set_wait_jump(player: usize, speed: f32) -> u32 {
    if da_pl_base_is_demo(player) != 0 {
        return 0;
    }
    if da_pl_base_is_status(player, 4) != 0 {
        return 0;
    }

    DBaseActor::at(player as usize).set_forward_speed(0.0);
    DBaseActor::at(player as usize).speed().set_y(speed);
    let _ = call_actor_slot3(
        player,
        0x294,
        E246_WAITJUMP_DESCRIPTOR_8035465C as u32,
        0,
    );
    1
}

// ---------------------------------------------------------------------------
// 0x80048C30 - table slot 256 (vtable +0x408): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// Sits immediately before `0x80048C40`, which reports the actor's `+0x38D`
/// byte to `0x8008FB60` with `&DAT_80307C38`; this leaf is the default form of
/// that report and shares none of its arguments.
///
/// # Original (untabled)
/// - Address: `0x80048C30`, 8 B (`li r3,0`; `bclr` at `0x80048C34`; eight zero
///   bytes up to `0x80048C40`)
/// - Table: slot 256 of `0x803084D0`, i.e. vtable offset `+0x408`; not present
///   in `0x8032679C`
/// - Reach: `vcall(actor, 0x408)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::setHipAttackOnEnemy(mVec3_c*)`
pub unsafe fn da_pl_base_set_hip_attack_on_enemy() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x80051350 - table slot 257 (vtable +0x40C): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Directly before `0x80051360` (slot 245, wave 245) and then the real
/// `0x80051370`, which clears action bits 101, 102, 104-106, 108-110 and 126
/// through [`da_pl_base_off_status`]. Three consecutive slots therefore name three
/// distinct 4-byte words; only the last one does work.
///
/// # Original (untabled)
/// - Address: `0x80051350`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80051360`)
/// - Table: slot 257 of `0x803084D0`, i.e. vtable offset `+0x40C`; not present
///   in `0x8032679C`
/// - Reach: `vcall(actor, 0x40C)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::clearJumpActionInfo(int)`
pub unsafe fn da_pl_base_clear_jump_action_info() {}

// ---------------------------------------------------------------------------
// 0x80057C30 - table slot 258 (vtable +0x410): 8-byte stub, then the
// unreachable 0x80057C40 flag-set body (set flag 0xAC, bump +0x1084)
// ---------------------------------------------------------------------------

/// Sets event flag `0xAC` and increments the counter word at `+0x1084`.
///
/// The exact counterpart of [`da_pl_base_clear_follow_mame_kuribo`], which clears the same flag `0xAC`
/// and rotates the counter into the `+0x1088` scratch word. [`da_pl_base_get_follow_mame_kuribo`]
/// reads that scratch word back. The pair brackets a wait: the flag is set for
/// the whole countdown and the accumulated frame count is published when it is
/// cleared.
///
/// # Original (untabled)
/// - Address: `0x80057C40`, 60 B (`stwu r1,-0x10`; `mfspr r0,LR`;
///   `li r4,172`; `stw r0`; `stw r31,0xC(r1)`; `mr r31,r3`;
///   `bl 0x80056C70`; load `+0x1084`, `addi r0,r3,1`, store back; restore and
///   `bclr` at `0x80057C78`)
/// - Table: none. Neither a pointer word nor any `b`/`bl` in `main.dol` targets
///   `0x80057C40`; it sits directly after the slot-258 stub and is unreachable
///   in the shipped image. Recorded for completeness.
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `player`: gameplay player object; `+0x1084` is the counter word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets one event flag and increments one word in the actor.
///
/// # Safety
/// `player` must be writable through `+0x1084` and the flag id must select a
/// word inside the actor's flag array (the original does no bounds check).
///
/// # Confidence
/// high - the flag id, the `+0x1084` read/modify/write and the sibling
/// [`da_pl_base_clear_follow_mame_kuribo`] are all literal.
///
/// Symbol: `daPlBase_c::onFollowMameKuribo()`
pub unsafe fn da_pl_base_on_follow_mame_kuribo(player: usize) {
    da_pl_base_on_status(player, 0xAC);
    let count = crate::game::layouts::DaPlBase::at(player as usize).unk_1084();
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1084(count.wrapping_add(1));
}

/// Returns a constant `0`.
///
/// # Original (untabled)
/// - Address: `0x80057C30`, 8 B: `li r3,0` / `bclr 20,0`
/// - Table: slot 258 of `0x803084D0` (vtable offset `+0x410`) and slot 258 of
///   `0x8032679C`
/// - Reach: `vcall(actor, 0x410)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Returns
/// `0`.
///
/// # Safety
/// None; the body touches no memory.
///
/// # Confidence
/// high - two literal instructions.
///
/// Symbol: `daPlBase_c::setSwimSpeed(float, float)`
pub unsafe fn da_pl_base_set_swim_speed() -> u32 {
    0
}

// ---------------------------------------------------------------------------
// 0x8004C990 - table slot 259 (vtable +0x414): terrain/state-selected effect
// ---------------------------------------------------------------------------

/// Emits the action effect selected by the terrain and action state.
///
/// When the terrain/pose word `+0x1090` is `5` the fixed effect id `0x102` is
/// emitted. Otherwise the effect is `table[+0x111C]`, where the thirteen-word
/// table at [`E246_EFFECT_TABLE_80354690`] is filled on the first call only
/// with [`E246_ACTION_EFFECTS`] and guarded by the SDA byte
/// [`E246_EFFECT_TABLE_READY_80429C88`]. The index is computed as
/// `(state << 2) & 0x3FFF_FFFC`, i.e. word stride with a 30-bit truncation and
/// no bounds check.
///
/// Both paths end in [`da_pl_base_start_foot_sound_player`], which skips the emission while
/// [`da_pl_base_is_sound_off`] reports playback blocked and otherwise spawns through
/// `0x8019A6D0` with `abs(+0x10C)` as an `f64`.
///
/// # Original (untabled)
/// - Address: `0x8004C990`, 208 B (`stwu r1,-0x10`; save `r31`/`r30`;
///   `lwz r0,0x1090(r3)` compare `5`; `li r4,0x102` + `bl 0x80058110`;
///   `lbz r0,r13-0x59F8` + `extsb.` guard; `lis r31,0x8035` +
///   `addi r11,r31,0x4690` and thirteen `stw`s; `stb` of the guard byte;
///   `lwz r0,0x111C(r3)` + `rlwinm r0,r0,2,0,29` + `lwzx` + `bl 0x80058110`;
///   restore and `bclr` at `0x8004CA5C`)
/// - Table: slot 259 of `0x803084D0`, i.e. vtable offset `+0x414`; also the
///   mixed run entry `0x80325834`
/// - Reach: `vcall(actor, 0x414)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `player`: gameplay player object; `+0x1090` is the terrain/pose word and
///   `+0x111C` the action state.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// On its first call writes the thirteen-word table and the SDA guard byte;
/// calls [`da_pl_base_start_foot_sound_player`] exactly once, which may spawn an effect.
///
/// # Safety
/// `+0x111C` must select one of the thirteen words, `0x80354690` and
/// `0x80429C88` must be writable and `player + 0x10C` readable (both are
/// start-up/BSS globals in the original).
///
/// # Confidence
/// high - both branches, all thirteen stored ids, the guard byte address and
/// the final `lwzx` index computation are literal; the id meanings are
/// `// unknown:`.
///
/// Symbol: `daPlBase_c::setLandSE()`
pub unsafe fn da_pl_base_set_land_se(player: usize) {
    if crate::game::layouts::DaPlBase::at(player as usize).powerup() == 5 {
        da_pl_base_start_foot_sound_player(player, 0x102);
        return;
    }

    if platform::read_u8(E246_EFFECT_TABLE_READY_80429C88) == 0 {
        for (index, effect) in E246_ACTION_EFFECTS.iter().enumerate() {
            platform::write_u32(E246_EFFECT_TABLE_80354690 + index * 4, *effect);
        }
        platform::write_u8(E246_EFFECT_TABLE_READY_80429C88, 1);
    }

    let offset = (crate::game::layouts::DaPlBase::at(player as usize).state() << 2) & 0x3FFF_FFFC;
    let effect = platform::read_u32(E246_EFFECT_TABLE_80354690 + offset as usize);
    da_pl_base_start_foot_sound_player(player, effect);
}

// ---------------------------------------------------------------------------
// 0x80058860 - table slot 260 (vtable +0x418): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Penultimate member of the mixed `0x80058850..0x800588F0` run; the word
/// before it, `0x80058850`, is slot 261. Both are bare, like `0x80058870`
/// (slot 246) and `0x80058880` (slot 237).
///
/// # Original (untabled)
/// - Address: `0x80058860`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80058870`)
/// - Table: slot 260 of `0x803084D0`, i.e. vtable offset `+0x418`; not present
///   in `0x8032679C`
/// - Reach: `vcall(actor, 0x418)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::set1UpKinokoEffect()`
pub unsafe fn da_pl_base_set1_up_kinoko_effect() {}

// ---------------------------------------------------------------------------
// 0x80058850 - table slot 261 (vtable +0x41C): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Head of the mixed `0x80058850..0x800588F0` run, whose remaining members are
/// slots 260, 246, 237, 236, 235, 234, 218, 75, 53 and 52. With this slot every
/// member of the run now has a body, and the run's `0x800588A0..0x800588D0`
/// words (slots 235, 234, 218 and 75) are the four `li r3,0` answers among them.
///
/// # Original (untabled)
/// - Address: `0x80058850`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80058860`)
/// - Table: slot 261 of `0x803084D0`, i.e. vtable offset `+0x41C`; not present
///   in `0x8032679C`
/// - Reach: `vcall(actor, 0x41C)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
///
/// Symbol: `daPlBase_c::setFlagGetEffect()`
pub unsafe fn da_pl_base_set_flag_get_effect() {}

// ===========================================================================
// Player-class vtable `0x803084C8`, method array `0x803084D0` (wave 247, lane E)
// ===========================================================================
//
// Closing block. Continuation from slot 250 (wave 246 lane E); by wave 247 the
// only words of `0x803084D0` without a body were 263, 264, 266, 267, 268, 271,
// 273 and 274. Three of those eight are **shared with the WorldMap actor's
// vtable** and already carry a body in `game::worldmap` (wave 246 lane B):
//
// - 263 (`0x800576A0`) -> [`crate::game::worldmap::da_pl_base_set_z_position_800576a0`]
// - 264 (`0x80057760`) -> [`crate::game::worldmap::da_pl_base_set_z_position_80057760`]
// - 266 (`0x80057810`) -> [`crate::game::worldmap::da_pl_base_off_z_pos_set_none`]
//
// They are not redefined here; the Rust name is global, so the shared body
// closes the slot in both tables. This lane adds the five bodies that had no
// translation anywhere in `src`.
//
// | slot | table word | vtable offset | target | extent | role |
// |---:|---|---:|---|---:|---|
// | 263 | `0x803088EC` | `+0x424` | `0x800576A0` | 180 B | countdown into `+0xB4` (shared) |
// | 264 | `0x803088F0` | `+0x428` | `0x80057760` | 112 B | set flag `0x99`, `cap - countdown` (shared) |
// | 266 | `0x803088F8` | `+0x430` | `0x80057810` | 8 B | clear flag `0x99` (shared) |
// | 267 | `0x803088FC` | `+0x434` | `0x80058050` | 84 B | start cue row through `0x8019A970` |
// | 268 | `0x80308900` | `+0x438` | `0x800580B0` | 84 B | start cue row through `0x8019AA70` |
// | 271 | `0x8030890C` | `+0x444` | `0x80047480` | 16 B | signed halfword from the `0x8042B880` table |
// | 273 | `0x80308914` | `+0x44C` | `0x8004C470` | 12 B | store `-4.0f` at `+0x118` |
// | 274 | `0x80308918` | `+0x450` | `0x80057B60` | 8 B | constant `0` answer |
//
// The five new bodies measure **200 B**: two 84-byte cue-row wrappers, two
// 12-byte leaves and one 8-byte `li r3,0` answer.
//
// # Census
// `0x803084D0` is documented as 275 method words, `0x803084D0..0x8030891C`
// (`docs/UNTABLED_POINTER_TABLES.md`), and `0x8030891C` (slot 275) is the
// `0x0` terminator. With this block **slots 0-274 are all covered: 275/275**.
// 270 were already covered before this lane (including the three shared bodies
// above), and these five close the remainder. Nothing in the table is left
// untranslated.
//
// # Sharing
// Pointer occurrences over the whole image (`work/wave247/laneE_share.mjs`):
//
// - `0x80058050` also appears at `0x80325854` (WorldMap vtable slot 269),
//   `0x800580B0` at `0x80325858` (slot 270) and `0x80047480` at `0x80325864`
//   (slot 273);
// - `0x8004C470` also appears at `0x80326BE0`, i.e. slot 273 of the second
//   player method array `0x8032679C`;
// - `0x80057B60` appears only in `0x803084D0`;
// - the three shared bodies above also appear at `0x80325844`/`0x80325848`/
//   `0x80325850` (WorldMap slots 265, 266 and 268).
//
// All five are untabled: no `functions.csv` row, no Ghidra export and no
// ledger entry. Evidence is the raw image disassembly in
// `work/wave247/laneE_dis.txt`.

// ---------------------------------------------------------------------------
// Wave-247 lane-E constants
// ---------------------------------------------------------------------------

/// Angle table at `0x8042B880` (`r2 - 0x7800`): the four leading signed
/// halfwords are `0x3000`, `-0x3000`, `0x4000`, `-0x4000`, and the block from
/// `0x8042B888` on is the adjacent float constant pool.
///
/// [`da_pl_base_get_muki_angle`] indexes it with the low byte of the argument and does not
/// bound the index, exactly like the sibling [`da_pl_base_get_beside_muki_angle`] indexes
/// [`W72_ANGLE_TABLE_8042B884`] four bytes later.
pub(crate) const E247_ANGLE_TABLE_8042B880: usize = 0x8042_B880;

// ---------------------------------------------------------------------------
// 0x80058050 - table slot 267 (vtable +0x434): start a cue row (3-arg)
// ---------------------------------------------------------------------------

/// Starts a sound cue row through [`crate::audio::ax::start_cue_row_via_vtable_8019a970`] when
/// [`da_pl_base_is_sound_off`] says playback is not blocked.
///
/// The wrapper is the cue-table sibling of [`da_pl_base_start_sound_player_80057e70`]: the same argument
/// shuffle (`r31 = r4`, `r4 = r5`) feeds the predicate `mode`, and the body then
/// calls the row starter with `(interface, param_2, 0)` instead of dispatching
/// interface slot `+0x24` inline. `0x8019A970` performs the `0x47` row bound and
/// the four-bank lookup before it forwards to that same slot.
///
/// # Original (untabled)
/// - Address: `0x80058050`, 84 B (`bclr 20,0` at `0x800580A0`; twelve zero
///   bytes up to `0x800580B0`)
/// - Table: slot 267 of `0x803084D0`, i.e. vtable offset `+0x434`
/// - Also `0x80325854`, slot 269 of the WorldMap vtable `0x80325420`
/// - Reach: `vcall(actor, 0x434, param_2, mode)`
/// - Not in `functions.tsv`; no Ghidra export
/// - Prologue `stwu r1,-16`/`mflr`, `r30` and `r31` saved
///
/// # Arguments
/// * `player` - gameplay player; `+0xDEC` is the interface object.
/// * `param_2` - cue row index forwarded in `r4` to `0x8019A970`.
/// * `mode` - playback mode forwarded to [`da_pl_base_is_sound_off`].
///
/// # Returns
/// Nothing; the row pointer the starter returns is discarded.
///
/// # Side effects
/// One cue-row start on the `+0xDEC` interface, which may spawn sound/virtual
/// work, and only when playback is not blocked.
///
/// # Safety
/// `player + 0xDEC` must point at a live cue table object whose vtable exposes
/// callable `+0x1C`/`+0x24` slots, and `param_2` must stay in the static table
/// range.
///
/// # Confidence
/// high - the predicate argument, the `r5 = 0` third argument and the callee
/// address are literal; the sibling [`da_pl_base_start_sound_player_80057e70`] fixes the wrapper shape.
pub unsafe fn start_cue_row_if_sound_on_80058050(player: usize, param_2: u32, mode: u32) {
    if da_pl_base_is_sound_off(player, mode) == 0 {
        let _ = crate::audio::ax::start_cue_row_via_vtable_8019a970((player + INTERFACE_0DEC) as u32, param_2, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x800580B0 - table slot 268 (vtable +0x438): start a cue row (2-arg)
// ---------------------------------------------------------------------------

/// Starts a sound cue row through [`crate::audio::ax::start_cue_row_via_slot28_8019aa70`] when
/// [`da_pl_base_is_sound_off`] says playback is not blocked.
///
/// The two-argument counterpart of [`start_cue_row_if_sound_on_80058050`], matching the pair
/// [`da_pl_base_start_sound_player_80057e70`]/[`da_pl_base_hold_sound_player_80057f60`]: `0x8019AA70` validates the row and then
/// forwards to interface slot `+0x28` with `(interface, row id)`. The original
/// still loads `r5 = 0` before the call; that word is not part of the callee's
/// two-argument prototype.
///
/// # Original (untabled)
/// - Address: `0x800580B0`, 84 B (`bclr 20,0` at `0x80058100`; twelve zero
///   bytes up to `0x80058110`)
/// - Table: slot 268 of `0x803084D0`, i.e. vtable offset `+0x438`
/// - Also `0x80325858`, slot 270 of the WorldMap vtable `0x80325420`
/// - Reach: `vcall(actor, 0x438, param_2, mode)`
/// - Not in `functions.tsv`; no Ghidra export
/// - Prologue `stwu r1,-16`/`mflr`, `r30` and `r31` saved
///
/// # Arguments
/// * `player` - gameplay player; `+0xDEC` is the interface object.
/// * `param_2` - cue row index forwarded in `r4` to `0x8019AA70`.
/// * `mode` - playback mode forwarded to [`da_pl_base_is_sound_off`].
///
/// # Returns
/// Nothing; the row pointer the starter returns is discarded.
///
/// # Side effects
/// One cue-row start on the `+0xDEC` interface, only while playback is not
/// blocked.
///
/// # Safety
/// `player + 0xDEC` must point at a live cue table object whose vtable exposes a
/// callable `+0x28` slot, and `param_2` must stay in the static table range.
///
/// # Confidence
/// high - the predicate argument and callee address are literal; the tail of
/// [`da_pl_base_hold_sound_player_80057f60`] confirms the `+0x28` target semantics.
pub unsafe fn start_cue_row_if_sound_on_slot28_800580b0(player: usize, param_2: u32, mode: u32) {
    if da_pl_base_is_sound_off(player, mode) == 0 {
        let _ = crate::audio::ax::start_cue_row_via_slot28_8019aa70((player + INTERFACE_0DEC) as u32, param_2);
    }
}

// ---------------------------------------------------------------------------
// 0x80047480 - table slot 271 (vtable +0x444): signed halfword from the table
// ---------------------------------------------------------------------------

/// Reads one signed halfword from the leading angle table, indexed by the low
/// byte of `index`.
///
/// `rlwinm r0,r4,1,23,30` computes `(index & 0xFF) * 2`, `addi r3,r2,-0x7800`
/// forms `0x8042B880`, and `lhax r3,r3,r0` sign-extends the entry. The sibling
/// [`da_pl_base_get_beside_muki_angle`] performs the identical read against `0x8042B884`, four bytes
/// later; this slot is its `+0x444` virtual producer. Slots `+0x444` and
/// `+0x448` are the pair [`da_pl_base_turn_angle`]/[`da_pl_base_add_calc_angle_y`] use for heading work.
///
/// # Original (untabled)
/// - Address: `0x80047480`, 16 B (`rlwinm`; `addi`; `lhax`; `bclr` at
///   `0x8004748C`)
/// - Table: slot 271 of `0x803084D0`, i.e. vtable offset `+0x444`
/// - Also `0x80325864`, slot 273 of the WorldMap vtable `0x80325420`
/// - Reach: `vcall(actor, 0x444, index)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// * `_this` - ignored by the original; kept for the virtual signature.
/// * `index` - table index; only the low eight bits are used.
///
/// # Returns
/// The halfword at `0x8042B880 + 2 * (index & 0xFF)`, sign-extended to `i32`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The table base plus `2 * (index & 0xFF)` must be readable. The index is not
/// bounded, so large indices read the adjacent float constant pool.
///
/// # Confidence
/// high - the mask, stride, base (`r2 = 0x80433080`) and signed load are
/// literal; the element type follows from the `* 2` stride and `lhax`.
///
/// Symbol: `daPlBase_c::getMukiAngle(unsigned char)`
pub unsafe fn da_pl_base_get_muki_angle(_this: usize, index: u32) -> i32 {
    let addr = E247_ANGLE_TABLE_8042B880 + (index & 0xFF) as usize * 2;
    platform::read_u16(addr) as i16 as i32
}

// ---------------------------------------------------------------------------
// 0x8004C470 - table slot 273 (vtable +0x44C): reset `+0x118` to `-4.0`
// ---------------------------------------------------------------------------

/// Stores the fall-speed cap `-4.0f` (`0x8042B8E0`, `r2 - 0x77A0`) at `+0x118`.
///
/// The 12-byte leaf sits immediately before the tabled [`da_pl_base_gravity_set`] speed
/// selector, and `+0x118` is the vertical reference that [`d_base_actor_calc_fall_speed`] steps
/// `+0xEC` toward. The body is the unconditional counterpart of the `-4.0`
/// write [`da_pl_base_set_jump_gravity`] makes on its short branch.
///
/// # Original (untabled)
/// - Address: `0x8004C470`, 12 B (`lfs f0,r2-0x77A0`; `stfs f0,0x118(r3)`;
///   `bclr` at `0x8004C478`)
/// - Table: slot 273 of `0x803084D0`, i.e. vtable offset `+0x44C`
/// - Also `0x80326BE0`, slot 273 of the second player array `0x8032679C`
/// - Reach: `vcall(actor, 0x44C)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// * `player` - gameplay player; `+0x118` is the vertical reference.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One float store at `+0x118`.
///
/// # Safety
/// `player + 0x118` must be writable.
///
/// # Confidence
/// high - the constant is `-4.0f` per the image word `0xC0800000`, already
/// named [`W18_NEG_FOUR`] in this file, and both instructions are literal.
///
/// Symbol: `daPlBase_c::maxFallSpeedSet()`
pub unsafe fn da_pl_base_max_fall_speed_set(player: usize) {
    DBaseActor::at(player as usize).set_fall_speed_limit(W18_NEG_FOUR);
}

// ---------------------------------------------------------------------------
// 0x80057B60 - table slot 274 (vtable +0x450): constant 0 answer
// ---------------------------------------------------------------------------

/// Always answers `0` (`li r3,0`).
///
/// Sixth copy of the `0x80057B30` default leaf and the last word of the
/// descending default group: `0x80057B60` itself is named only here, while the
/// five siblings four bytes apart are slots 250-254. Slot 274 is the final
/// method word of `0x803084D0`.
///
/// # Original (untabled)
/// - Address: `0x80057B60`, 8 B (`li r3,0`; `bclr` at `0x80057B64`; eight zero
///   bytes up to `0x80057B70`)
/// - Table: slot 274 of `0x803084D0`, i.e. vtable offset `+0x450`; not present
///   in `0x8032679C`
/// - Reach: `vcall(actor, 0x450)`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the two words are literal.
///
/// Symbol: `daPlBase_c::setDamage2(dActor_c*, daPlBase_c::DamageType_e)`
pub unsafe fn da_pl_base_set_damage2() -> u32 {
    0
}
// ===========================================================================
// Wave 268 lane E - `0x80323D38`, the class vtable of the world-map fireball
// actor (the `0x8004xxxx` half of the 78-slot run)
// ===========================================================================
//
// `0x80323D40..0x80323E77` is a 78-slot class vtable. The two words at
// `0x80323D38`/`0x80323D3C` are zero (offset-to-top and RTTI), all 78 slots
// hold distinct executable targets, `0x80323E78` is the zero terminator and
// `0x80323E7C` is a second zero word. `0x8011A470` allocates the `0x560`-byte
// object, installs this table at `+0x60` (`lis r3,0x8032` /
// `addi r3,r3,0x3D38` at `0x8011A4F8`/`0x8011A504`, then `stw r3,0x60(r30)` at
// `0x8011A520`) and the `0x80329958` destructor interface at `+0x42C`. The
// constructor word `0x8011A470` sits immediately before the header at
// `0x80323D18`, beside the `"Wm_mr_fireball_hit"` name at `0x80323D24`.
//
// Identity: this is the class vtable of the `0x560`-byte **world-map fireball
// actor** (`daFireBall_Base_c` family). The already translated neighbours
// `0x80040EC0`/`0x80040F70` in this file call it "the fireball actor"; slot 1
// (`0x80064350`) and slots 4/5 (`0x80064390`/`0x800643E0`) are the shared base
// virtuals of the sibling `0x80325420` map-object vtable opened by wave 230,
// and slot 0 dispatches through its own `+0x60` vtable offsets `+0x110..+0x11C`
// (slots 66, 67, 68 and 69). `0x800414E0`, also in this file, builds the four
// `daFireBall_Base_c` state descriptors this table's handlers pass around.
//
// Census at lane start: 78 slots, 45 covered, 33 uncovered, of which 13 are
// prologue-shaped (`stwu`), 5 other untabulated, 12 one-word `blr` and 3
// one-word `b`. The six bodies below (slots 0, 6, 7, 9, 30 and 57) are the
// `0x8004xxxx` half of the first twelve prologue targets in table order; the
// other six live in the `0x8011Axxx` band owned by `game::worldmap` and are in
// `src/game/worldmap.rs`. The thirteenth prologue target, slot 74
// (`0x800411D0`), is left for the next pass.

/// `0x80162510` - finishes the actor: sets `+0x0B`, then calls class slot
/// `+0x38`.
pub(crate) const E268_FN_80162510: usize = 0x8016_2510;

/// `0x8008E770(object, position) -> u8` - owner-byte lookup used when the
/// actor starts; returns `0xFF` when no record matches.
pub(crate) const E268_FN_8008E770: usize = 0x8008_E770;

/// `r13 - 0x54B8` = `0x8042A1C8`: the current WorldMap player object. Its
/// `+0x120E` byte selects the entry in the `0x3B0`-byte player table below.
pub(crate) const E268_SDA_54B8_PLAYER: usize = 0x8042_A1C8;

/// `r13 - 0x57E8` = `0x80429E98`: base of the per-player `0x3B0`-byte table
/// (944 = `0x3B0` stride) indexed through the player's `+0x120E` byte.
pub(crate) const E268_SDA_57E8_TABLE: usize = 0x8042_9E98;

/// `r2 - 0x7950` = `0x8042B730`: the `0.0f` word stored into `+0xD0..+0xD8`.
pub(crate) const E268_ZERO_8042B730: usize = 0x8042_B730;

/// `0x80353F0C`: the `Move` state descriptor built by [`sinit_d_a_fireball_base_cpp`].
pub(crate) const E268_STATE_DESC_MOVE: usize = 0x8035_3F0C;

/// `0x80353F4C`: the `Kill` state descriptor (second `0x40`-byte record).
pub(crate) const E268_STATE_DESC_KILL: usize = 0x8035_3F4C;

/// `0x80353F8C`: the `EatIn` state descriptor (third `0x40`-byte record).
pub(crate) const E268_STATE_DESC_EAT_IN: usize = 0x8035_3F8C;

/// Calls `0x80075270(terrain, x, y, out) -> u32`, the two-axis height query.
///
/// The original passes the `+0x38F` byte in `r3`, the `+0xAC`/`+0xB0` position
/// in `f1`/`f2` and the `+0x418` stack record in `r4`.
///
/// # Safety
/// `out` must have room for the record the callee writes.
pub(crate) unsafe fn e268_height_query(terrain: u32, x: f32, y: f32, out: usize) -> u32 {
    let function = crate::platform::guest_fn!(0x8007_5270usize, fn(u32, f32, f32, u32) -> u32);
    function(terrain, x, y, out as u32)
}

// ---------------------------------------------------------------------------
// 0x80040960 - table slot 0: start the fireball actor
// ---------------------------------------------------------------------------

/// Starts the fireball actor.
///
/// The body first runs its own `+0x114` and `+0x110` virtuals; either returning
/// zero sends the actor to the finish helper `0x80162510` and returns `0`.
/// Otherwise it resolves the owning player byte, applies the four class
/// virtuals `+0x114`, `+0x110`, `+0x118`, `+0x11C`, raises `0x80` in `+0x120`,
/// zeroes the three `+0xD0..+0xD8` floats, seeds `+0x36D = 4`, posts
/// `(+0x3D0, 2)` to the `+0x3EC` interface slot `+0x08`, runs the height query
/// into `+0x410`, snapshots the position into `+0x41C..+0x424` and finally
/// hands the `Move` descriptor `0x80353F0C` to the `+0x394` interface slot
/// `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80040960`, 360 B (`bclr 20,0` at `0x80040AC4`; the next
///   `functions.tsv` entry is `0x80040B00` after 8 bytes of padding)
/// - Table: slot 0 of `0x80323D40`, i.e. vtable `0x80323D38 + 0x08`
/// - Reach: `vcall(object, 0x08)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `this`: the `0x560`-byte fireball actor.
///
/// # Returns
/// `1`, or `0` after the finish helper when either start virtual fails.
///
/// # Side effects
/// Calls `0x80162510`, `0x8008E770`, `0x80075270`; posts three virtuals and two
/// interface calls; writes `+0x349`, `+0x120`, `+0xD0..+0xD8`, `+0x36D`,
/// `+0x410` and `+0x41C..+0x424`.
///
/// # Safety
/// `this + 0x60`, `+0x394` and `+0x3EC` must hold live vtables and the current
/// WorldMap player at `0x8042A1C8` must be initialised.
///
/// # Confidence
/// high - every guard, virtual offset, field and the two state-descriptor
/// constants are literal transcriptions of the 90-instruction body.
pub unsafe fn fireball_actor_start_80040960(this: usize) -> u32 {
    if call_actor_slot1(this, 0x114) == 0 {
        platform::call1(E268_FN_80162510, this as u32);
        return 0;
    }
    if call_actor_slot1(this, 0x110) == 0 {
        platform::call1(E268_FN_80162510, this as u32);
        return 0;
    }

    // observed: `lbz` at `+0x120E`, `mulli 944`, `add` onto the table base.
    let stage = platform::read_u32(E268_SDA_54B8_PLAYER) as usize;
    let table = platform::read_u32(E268_SDA_57E8_TABLE) as usize;
    let entry = table + crate::game::layouts::DScStage::at(stage).unk_120e() as usize * 0x3B0;
    let owner_source = if PlUnkRecord3b0::at(entry as usize).unk_2c() != 0 {
        entry
    } else {
        0
    };
    let owner = platform::call2(
        E268_FN_8008E770,
        owner_source as u32,
        (this + 0xAC) as u32,
    );
    DActor::at(this as usize).set_unk_349(owner as u8);

    let _ = call_actor_slot1(this, 0x118);
    let _ = call_actor_slot1(this, 0x11C);

    DBaseActor::at(this as usize).set_flags_120(DBaseActor::at(this as usize).flags_120() | 0x80);
    let zero = read_f32(E268_ZERO_8042B730);
    DBaseActor::at(this as usize).center_offset().set_x(zero);
    DBaseActor::at(this as usize).center_offset().set_y(zero);
    DBaseActor::at(this as usize).center_offset().set_z(zero);
    DActor::at(this as usize).set_unk_36d(4);

    let _ = call_interface_slot2(this + 0x3EC, 0x08, (this + 0x3D0) as u32, 2);

    let height = e268_height_query(
        DActor::at(this as usize).layer() as u32,
        DBaseActor::at(this as usize).pos().x(),
        DBaseActor::at(this as usize).pos().y(),
        this + 0x418,
    );
    PlUnk80323d38::at(this).set_unk_410(height);
    PlUnk80323d38::at(this).set_unk_41c(DBaseActor::at(this as usize).pos().x());
    PlUnk80323d38::at(this).set_unk_420(DBaseActor::at(this as usize).pos().y());
    crate::game::layouts::PlUnk80323d38::at(this as usize).set_unk_424(DBaseActor::at(this as usize).pos().z());

    let _ = call_interface_slot(this + 0x394, 0x18, E268_STATE_DESC_MOVE as u32);
    1
}

// ---------------------------------------------------------------------------
// 0x80040B00 - table slot 7: continuation predicate
// ---------------------------------------------------------------------------

/// Reports whether the actor may continue its state chain.
///
/// Returns `0` when the shared `0x800643F0` test fails or when the `+0x0B`
/// byte is set. When `+0x408` is clear it returns `1` immediately. Otherwise it
/// asks the `+0x394` interface for the current record (slot `+0x28`), probes
/// that record through its own slot `+0x14` with the `Kill` descriptor
/// `0x80353F4C`, and falls back to the interface's descriptor setter (slot
/// `+0x18`) only when the probe returned zero.
///
/// # Original (untabled)
/// - Address: `0x80040B00`, 188 B (`bclr 20,0` at `0x80040BB8`; the next
///   `functions.tsv` entry is `0x80040BD0` after 4 bytes of padding)
/// - Table: slot 7 of `0x80323D40`, vtable offset `+0x24`
/// - Reach: `vcall(object, 0x24)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `this`: the fireball actor.
///
/// # Returns
/// `1` to continue, `0` to stop.
///
/// # Side effects
/// At most one probe and one descriptor setter on the `+0x394` interface.
///
/// # Safety
/// `this + 0x394` must hold a live interface; its `+0x28` slot must return an
/// object with a readable vtable.
///
/// # Confidence
/// high - the three guards, both interface slots and the descriptor constant
/// are literal.
pub unsafe fn fireball_state_may_continue_80040b00(this: usize) -> u32 {
    if platform::call1(W87_STATE_TEST_800643F0, this as u32) == 0 {
        return 0;
    }
    if platform::read_u8(this + FBase::OFFSET_DELETE_REQUEST) != 0 {
        return 0;
    }
    if PlUnk80323d38::at(this).unk_408() == 0 {
        return 1;
    }

    let member = call_interface_slot0(this + 0x394, 0x28);
    if call_interface_slot(member as usize, 0x14, E268_STATE_DESC_KILL as u32) != 0 {
        return 1;
    }
    let _ = call_interface_slot(this + 0x394, 0x18, E268_STATE_DESC_KILL as u32);
    1
}

// ---------------------------------------------------------------------------
// 0x80040BD0 - table slot 6: per-frame update
// ---------------------------------------------------------------------------

/// Per-frame fireball update.
///
/// Refreshes the `+0x394` interface, runs class slots `+0x120` and (when the
/// `Kill` descriptor is not already installed) `+0x124`, calls the position
/// snapshot [`light_proc`], runs the two-axis height query into `+0x410`, and
/// forwards the landing height to class slot `+0x128` on the first frame that
/// changes the query result. The update ends by arming `+0x408` when
/// [`cull_check`] reports a hit.
///
/// The body is skipped entirely while `+0x36C` is `2`.
///
/// # Original (untabled)
/// - Address: `0x80040BD0`, 416 B (`bclr 20,0` at `0x80040D6C`; the next
///   `functions.tsv` entry is `0x80040DC0` after 4 bytes of padding)
/// - Table: slot 6 of `0x80323D40`, vtable offset `+0x20`
/// - Reach: `vcall(object, 0x20)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `this`: the fireball actor.
///
/// # Returns
/// `1` unconditionally.
///
/// # Side effects
/// Up to five class virtuals, two interface calls, [`light_proc`],
/// [`cull_check`] and the height query; writes `+0x410` and `+0x408`.
///
/// # Safety
/// Both vtables must be live and `this + 0x418` must be a writable query
/// record.
///
/// # Confidence
/// high - the mode-2 guard, the selector ladder (`1..4`) and the previous-value
/// gate on `+0x410` are literal.
pub unsafe fn fireball_frame_update_80040bd0(this: usize) -> u32 {
    let _ = call_interface_slot0(this + 0x394, 0x10);
    let _ = call_actor_slot1(this, 0x120);

    if DActor::at(this as usize).unk_36c() != 2 {
        let member = call_interface_slot0(this + 0x394, 0x28);
        if call_interface_slot(member as usize, 0x14, E268_STATE_DESC_KILL as u32) == 0 {
            let _ = call_actor_slot1(this, 0x124);
            light_proc(this);

            let previous = PlUnk80323d38::at(this).unk_410();
            let height = e268_height_query(
                DActor::at(this as usize).layer() as u32,
                DBaseActor::at(this as usize).pos().x(),
                DBaseActor::at(this as usize).pos().y(),
                this + 0x418,
            );
            PlUnk80323d38::at(this).set_unk_410(height);

            if previous == 0 {
                match height {
                    1 => call_actor_slot_f32(this, 0x128, PlUnk80323d38::at(this).unk_418()),
                    2 => call_actor_slot_f32(this, 0x128, DBaseActor::at(this as usize).pos().y()),
                    // observed: height 3 calls `+0x12C`, height 4 `+0x130`.
                    3 => call_actor_slot_f32(this, 0x12C, PlUnk80323d38::at(this).unk_418()),
                    4 => call_actor_slot_f32(this, 0x130, PlUnk80323d38::at(this).unk_418()),
                    _ => {}
                }
            }
        }
    }

    if cull_check(this) != 0 {
        PlUnk80323d38::at(this).set_unk_408(1);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x80040D90 - table slot 9: refresh the `+0x3EC` interface
// ---------------------------------------------------------------------------

/// Runs the `+0x3EC` interface's slot `+0x10` and reports success.
///
/// The original uses `lwzu r12,0x3EC(r3)`, i.e. it loads the interface vtable
/// and keeps `r3 = this + 0x3EC` as the receiver.
///
/// # Original (untabled)
/// - Address: `0x80040D90`, 48 B (`bclr 20,0` at `0x80040DBC`)
/// - Table: slot 9 of `0x80323D40`, vtable offset `+0x2C`
/// - Reach: `vcall(object, 0x2C)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `this`: the fireball actor.
///
/// # Returns
/// `1` unconditionally.
///
/// # Side effects
/// One virtual call on the `+0x3EC` interface.
///
/// # Safety
/// `this + 0x3EC` must start with a live vtable.
///
/// # Confidence
/// high - the `lwzu` receiver and the single slot are literal.
pub unsafe fn call_member_3ec_slot_10_80040d90(this: usize) -> u32 {
    let _ = call_interface_slot0(this + 0x3EC, 0x10);
    1
}

// ---------------------------------------------------------------------------
// 0x80040F10 - table slot 30: post the `EatIn` descriptor
// ---------------------------------------------------------------------------

/// Runs class slot `+0x98`, then posts the `EatIn` descriptor `0x80353F8C` to
/// the `+0x394` interface slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80040F10`, 84 B (`bclr 20,0` at `0x80040F60`; the next
///   `functions.tsv` entry is `0x80040F70`)
/// - Table: slot 30 of `0x80323D40`, vtable offset `+0x80`
/// - Reach: `vcall(object, 0x80)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `this`: the fireball actor.
///
/// # Returns
/// Nothing observable.
///
/// # Side effects
/// One class virtual and one interface descriptor setter.
///
/// # Safety
/// Both vtables must be live.
///
/// # Confidence
/// high - both offsets and the descriptor address are literal.
pub unsafe fn call_slot_98_and_change_state_eat_in_80040f10(this: usize) {
    let _ = call_actor_slot1(this, 0x98);
    let _ = call_interface_slot(this + 0x394, 0x18, E268_STATE_DESC_EAT_IN as u32);
}

// ---------------------------------------------------------------------------
// 0x80041360 - table slot 57: stop and seed the state timer
// ---------------------------------------------------------------------------

/// Runs class slot `+0x98` and stores timer `10` at `+0x40C`.
///
/// # Original (untabled)
/// - Address: `0x80041360`, 64 B (`bclr 20,0` at `0x8004139C`; the next
///   `functions.tsv` entry is `0x800413A0` after 4 bytes of padding)
/// - Table: slot 57 of `0x80323D40`, vtable offset `+0xEC`
/// - Reach: `vcall(object, 0xEC)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `this`: the fireball actor.
///
/// # Returns
/// Nothing observable.
///
/// # Side effects
/// One class virtual and the `+0x40C` store.
///
/// # Safety
/// `this + 0x60` must hold a live vtable.
///
/// # Confidence
/// high - the slot and the constant are literal.
pub unsafe fn call_slot_98_and_set_timer_40c_80041360(this: usize) {
    let _ = call_actor_slot1(this, 0x98);
    PlUnk80323d38::at(this).set_unk_40c(10);
}

// ===========================================================================
// Wave 269 lane E - `0x80323D40` closure: the `0x8004xxxx`/`0x8006xxxx` half
// of the 78-slot world-map fireball vtable
// ===========================================================================
//
// `0x80323D40` is the class vtable of the `0x560`-byte `daFireBall_Base_c`
// family (see the wave-268 lane-E note above and [`fireball_actor_start_80040960`]). Wave 268
// translated its twelve prologue-shaped targets; this pass closes the table by
// translating the remaining 21 slots: one prologue body (slot 74), five
// untabulated leaves (slots 3, 58, 61, 71 and 75), twelve bare-`bclr` hooks
// and three tail-jump leaves.
//
// The `0x8004xxxx` and `0x8006xxxx` targets are here; the five `0x8011Axxx`
// targets live in `src/game/worldmap.rs`. The three `0x800672xx` hooks belong
// to the `0x80066EA0` actor family documented above (wave 212, lane B) rather
// than to `game::enemies`, which is why they are in this module.
//
// Census after this pass: 78 slots, 78 covered, 0 uncovered, 0 prologue.
//
// Control-flow convention used for the extents below: `bcctrl` and a
// conditional `bclr`/`bc` fall through, so a path only ends on `bclr 20,0` or
// on an unconditional branch (`b`, `bcctr` or `bclr 20`) that leaves the
// body's window.

/// `0x800944F0` - registers an object under the `Wm_mr_fireball_b` and
/// `Wm_mr_fireball_a` effect entries (names at `0x80311AF8`/`0x80311B0C`).
pub(crate) const E269_FN_800944F0: usize = 0x8009_44F0;

/// `0x80353FCC` - the fourth `0x40`-byte `daFireBall_Base_c` state descriptor,
/// one record after `EatIn` (`0x80353F8C`).
pub(crate) const E269_STATE_DESC_80353FCC: usize = 0x8035_3FCC;

/// `0x8042B740` (`r2 - 0x7940`) - `5500.0f`, the far-plane Z of the hit
/// records built by slot 74 and by `emit_iceball_hit_record_8011a970`.
pub(crate) const E269_F_8042B740_5500: usize = 0x8042_B740;

/// `0x8042B73C` (`r2 - 0x7944`) - `120.0f`, the value slot 75 returns.
pub(crate) const E269_F_8042B73C_120: usize = 0x8042_B73C;

/// `0x800412B0` - the empty stub slot 54 tail-jumps to.
pub(crate) const E269_STUB_800412B0: usize = 0x8004_12B0;

/// `0x800412C0` - the empty stub slot 56 tail-jumps to.
pub(crate) const E269_STUB_800412C0: usize = 0x8004_12C0;

// ---------------------------------------------------------------------------
// 0x80040D80 - table slot 71 (vtable +0x124): register the position pair
// ---------------------------------------------------------------------------

/// Hands the actor's `+0xAC` position pair to the effect registrar
/// `0x800944F0`, which enters the object under the two fireball hit names
/// `Wm_mr_fireball_b` and `Wm_mr_fireball_a`.
///
/// # Original (untabled)
/// - Address: `0x80040D80`, 8 B (`addi r3,r3,0xAC`, then `b 0x800944F0`)
/// - Table: slot 71 of `0x80323D40`, i.e. vtable offset `+0x124`
/// - Reach: `vcall(object, 0x124)` through the actor's `+0x60` vtable (from
///   slot 6, [`fireball_frame_update_80040bd0`])
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `this`: the fireball actor; only `+0xAC` is forwarded.
///
/// # Returns
/// Nothing observable.
///
/// # Side effects
/// `0x800944F0` performs two registrar calls on the forwarded pointer.
///
/// # Safety
/// `this + 0xAC` must be readable and the `0x800944F0` registries live.
///
/// # Confidence
/// high - the body is two instructions and the forwarded offset is literal.
pub unsafe fn fireball_register_hit_effects_thunk(this: usize) {
    platform::call1(E269_FN_800944F0, (this + 0xAC) as u32);
}

// ---------------------------------------------------------------------------
// 0x80040DC0 - table slot 12 (vtable +0x38): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// # Original (untabled)
/// - Address: `0x80040DC0`, 4 B (one `bclr`; three zero words up to
///   `0x80040DD0`, the `li r3,1` leaf)
/// - Table: slot 12 of `0x80323D40`, i.e. vtable offset `+0x38`
/// - Reach: `vcall(object, 0x38)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
pub unsafe fn noop_80040dc0() {}

// ---------------------------------------------------------------------------
// 0x80040FF0 - table slot 75 (vtable +0x134): constant `120.0` reply
// ---------------------------------------------------------------------------

/// Returns the constant `120.0f` from `0x8042B73C`.
///
/// # Original (untabled)
/// - Address: `0x80040FF0`, 8 B (`lfs f1,r2-0x7944`, then `bclr 20,0`)
/// - Table: slot 75 of `0x80323D40`, i.e. vtable offset `+0x134`
/// - Reach: `vcall(object, 0x134)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// `120.0f`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the constant is data, not state.
///
/// # Confidence
/// high - the load and the immediate are literal.
pub unsafe fn get_e269_f_8042b73c_120_80040ff0() -> f32 {
    read_f32(E269_F_8042B73C_120)
}

// ---------------------------------------------------------------------------
// 0x800411D0 - table slot 74 (vtable +0x130): emit the `0x283` hit effect
// ---------------------------------------------------------------------------

/// Emits the `0x283` fireball hit effect and its sound.
///
/// The body copies the `+0xAC` position into a two-word block, binds that block
/// with `0x80198C30(owner, 0x283, block, 0)`, posts the three-float record
/// `{+0xAC, scale, 5500.0f}` to the `0x800929F0` effect manager with flags
/// `(+0x38F << 16) | 6`, the `-1` sentinel and a three-word `0.6f` tint, then
/// plays sound id `25` at the actor's `x`/`y` and raises the `+0x408`
/// "effect live" word.
///
/// Same shape as the preceding `begin_yogan_splash` (effect `0x284`, sound `0x12`) and
/// as the post at `0x80065EC0`; the differences are the ids, the record layout
/// (three words here) and the fixed variant `6`.
///
/// `// inferred:` the `f32` argument is the value the caller wants in the
/// record's middle slot; slot 72 (`0x8011A970`) receives the height query there,
/// so the role is a height/level rather than a scale.
///
/// # Original (untabled)
/// - Address: `0x800411D0`, 212 B (`bclr 20,0` at `0x800412A0`; 12 zero bytes
///   up to `0x800412B0`, the first of the bare-`bclr` stubs)
/// - Table: slot 74 of `0x80323D40`, i.e. vtable offset `+0x130`
/// - Reach: `vcall(object, 0x130)` with `r3 = this`, `f1 = height`
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `this`: the fireball actor; `+0xAC..+0xB4` is the position and `+0x38F`
///   the layer byte.
/// - `height`: stored as the record's middle word.
///
/// # Returns
/// Nothing observable (the closing sound call's `r3` is not preserved).
///
/// # Side effects
/// One descriptor bind, one effect post, one sound call and `+0x408 = 1`.
///
/// # Safety
/// `this + 0xAC..+0xB4`, `+0x38F` and `+0x408` must be live, and the owner
/// `0x80429D60`, manager `0x80429EE8` and sound object `0x80429DD0` must be
/// initialised.
///
/// # Confidence
/// high - every id, offset and store is literal; the `0.6f` tint and the
/// `5500.0f` Z are read from `0x8042B748`/`0x8042B740`.
pub unsafe fn fireball_emit_hit_effect_800411d0(this: usize, height: f32) {
    let mut block = crate::platform::GuestLocal::new( [0u32; 2]);
    let block_addr = block.as_mut_ptr() as usize;
    d_audio_cvt_snd_objct_pos_8006a4b0(block_addr, this + 0xAC);
    crate::audio::ax::snd_objct_cmn_map_start_sound(
        platform::read_u32(W97_EFFECT_OWNER_80429D60),
        0x283,
        block_addr as u32,
        0,
    );

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = DBaseActor::at(this as usize).pos().x().to_bits();
    position[1] = height.to_bits();
    position[2] = platform::read_u32(E269_F_8042B740_5500);

    // observed: the same word is stored into the two three-float triples at
    // sp+0x10 and sp+0x1C; only the first is passed to the post.
    let tint = crate::platform::GuestLocal::new( [platform::read_u32(W97_EFFECT_SHARED_8042B748); 3]);
    platform::call5(
        W97_EFFECT_POST_800929F0,
        platform::read_u32(W97_EFFECT_MANAGER_80429EE8),
        position.as_ptr() as u32,
        ((DActor::at(this as usize).layer() as u32) << 16) | 6,
        0xFFFF_FFFF,
        tint.as_ptr() as u32,
    );

    w97_call_f64_f64_u32_u32(
        W97_EFFECT_SOUND_80078410,
        DBaseActor::at(this as usize).pos().x() as f64,
        DBaseActor::at(this as usize).pos().y() as f64,
        platform::read_u32(W97_EFFECT_POS_80429DD0),
        25,
    );
    PlUnk80323d38::at(this).set_unk_408(1);
}

// ---------------------------------------------------------------------------
// 0x800412E0 - table slot 60 (vtable +0xF8): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// One of the six one-word hooks in the `0x800412B0..0x8004135C` stub run; each
/// is followed by twelve zero bytes.
///
/// # Original (untabled)
/// - Address: `0x800412E0`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x800412F0`)
/// - Table: slot 60 of `0x80323D40`, i.e. vtable offset `+0xF8`
/// - Reach: `vcall(object, 0xF8)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
pub unsafe fn noop_800412e0() {}

// ---------------------------------------------------------------------------
// 0x800412F0 - table slot 62 (vtable +0x100): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// # Original (untabled)
/// - Address: `0x800412F0`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80041300`, the guarded descriptor post)
/// - Table: slot 62 of `0x80323D40`, i.e. vtable offset `+0x100`
/// - Reach: `vcall(object, 0x100)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
pub unsafe fn noop_800412f0() {}

// ---------------------------------------------------------------------------
// 0x80041300 - table slot 61 (vtable +0xFC): post the fourth state descriptor
// ---------------------------------------------------------------------------

/// Posts the fourth state descriptor `0x80353FCC` to the `+0x394` interface.
///
/// Both the mode guard and the call are literal: `lbz +0x36C` + `cmpli` +
/// `bclr 4,2` returns while `+0x36C` is not `2`; otherwise `lwzu r12,0x394(r3)`
/// loads the interface and `bcctr 20,0` tail-jumps through its slot `+0x18`
/// with the descriptor in `r4`.
///
/// # Original (untabled)
/// - Address: `0x80041300`, 36 B (`bcctr 20,0` at `0x80041320`; the `bclr` at
///   `0x80041324` is the neighbouring stub)
/// - Table: slot 61 of `0x80323D40`, i.e. vtable offset `+0xFC`
/// - Reach: `vcall(object, 0xFC)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `this`: the fireball actor.
///
/// # Returns
/// `this` when `+0x36C != 2`; otherwise the interface method's reply (the
/// `bcctr` tail forwards `r3`).
///
/// # Side effects
/// One interface descriptor setter on the `+0x36C == 2` path only.
///
/// # Safety
/// `this + 0x36C` must be readable and, on the taken path, `this + 0x394` must
/// start with a live vtable.
///
/// # Confidence
/// high - the byte guard and the interface offset are literal, and `bclr 4,2`
/// is "return when CR0.EQ is clear".
pub unsafe fn post_state_desc_if_mode2_80041300(this: usize) -> u32 {
    if DActor::at(this as usize).unk_36c() != 2 {
        return this as u32;
    }
    call_interface_slot(this + 0x394, 0x18, E269_STATE_DESC_80353FCC as u32)
}

// ---------------------------------------------------------------------------
// 0x80041330 - table slot 63 (vtable +0x104): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// # Original (untabled)
/// - Address: `0x80041330`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80041340`)
/// - Table: slot 63 of `0x80323D40`, i.e. vtable offset `+0x104`
/// - Reach: `vcall(object, 0x104)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
pub unsafe fn noop_80041330() {}

// ---------------------------------------------------------------------------
// 0x80041340 - table slot 65 (vtable +0x10C): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// # Original (untabled)
/// - Address: `0x80041340`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80041350`)
/// - Table: slot 65 of `0x80323D40`, i.e. vtable offset `+0x10C`
/// - Reach: `vcall(object, 0x10C)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
pub unsafe fn noop_80041340() {}

// ---------------------------------------------------------------------------
// 0x80041350 - table slot 64 (vtable +0x108): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// Table order is slot 64, not slot 65: `0x80041340` (slot 65) sits eight bytes
/// above this hook, and `0x80041360` (slot 57) follows after the padding.
///
/// # Original (untabled)
/// - Address: `0x80041350`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80041360`, [`call_slot_98_and_set_timer_40c_80041360`])
/// - Table: slot 64 of `0x80323D40`, i.e. vtable offset `+0x108`
/// - Reach: `vcall(object, 0x108)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
pub unsafe fn noop_80041350() {}

// ---------------------------------------------------------------------------
// 0x800413A0 - table slot 59 (vtable +0xF4): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// # Original (untabled)
/// - Address: `0x800413A0`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x800413B0`, [`decrement_timer_finish_on_expiry_800413b0`])
/// - Table: slot 59 of `0x80323D40`, i.e. vtable offset `+0xF4`
/// - Reach: `vcall(object, 0xF4)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
pub unsafe fn noop_800413a0() {}

// ---------------------------------------------------------------------------
// 0x800413B0 - table slot 58 (vtable +0xF0): expiry countdown
// ---------------------------------------------------------------------------

/// Decrements the `+0x40C` timer and finishes the actor when it expires.
///
/// `addic. r0,r4,-1` leaves the new value in `r0` and CR0, `stw` writes it back,
/// and `bclr 12,1` returns while the result is still positive. On the
/// zero-or-negative tick the body falls through to the unconditional
/// `b 0x80162510`, the finish helper used by [`fireball_actor_start_80040960`].
///
/// Slot 57 ([`call_slot_98_and_set_timer_40c_80041360`]) arms this timer with `10`.
///
/// # Original (untabled)
/// - Address: `0x800413B0`, 20 B (`b 0x80162510` at `0x800413C0`; `bclr` at
///   `0x800413C4` is the neighbouring stub)
/// - Table: slot 58 of `0x80323D40`, i.e. vtable offset `+0xF0`
/// - Reach: `vcall(object, 0xF0)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `this`: the fireball actor.
///
/// # Returns
/// Nothing observable.
///
/// # Side effects
/// Writes `+0x40C`; on expiry tail-calls the finish helper.
///
/// # Safety
/// `this + 0x40C` must be readable and writable and the finish helper's class
/// vtable live.
///
/// # Confidence
/// high - `bclr 12,1` is "return when CR0.GT", i.e. while the decremented word
/// stays positive.
pub unsafe fn decrement_timer_finish_on_expiry_800413b0(this: usize) {
    let left = PlUnk80323d38::at(this).unk_40c().wrapping_sub(1);
    PlUnk80323d38::at(this).set_unk_40c(left);
    if (left as i32) <= 0 {
        platform::call1(E268_FN_80162510, this as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x800413F0 - table slot 31 (vtable +0x84): alias of the hit effect
// ---------------------------------------------------------------------------

/// Tail-jumps to [`kill`], the `Wm_mr_fireball_hit` effect spawner.
///
/// # Original (untabled)
/// - Address: `0x800413F0`, 4 B (one `b 0x80040EC0`)
/// - Table: slot 31 of `0x80323D40`, i.e. vtable offset `+0x84`
/// - Reach: `vcall(object, 0x84)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `this`: the fireball actor, forwarded unchanged.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Exactly those of [`kill`]: one effect spawn and `+0x408 = 1`.
///
/// # Safety
/// As [`kill`].
///
/// # Confidence
/// high - the branch target is literal and resolves to the translated body.
pub unsafe fn kill_thunk(this: usize) {
    kill(this);
}

// ---------------------------------------------------------------------------
// 0x80067230 - table slot 51 (vtable +0xD4): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// One of the three bare stubs already named in the wave-212 lane-B note on the
/// `0x80066EA0` actor family (this module owns that band).
///
/// # Original (untabled)
/// - Address: `0x80067230`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80067240`)
/// - Table: slot 51 of `0x80323D40`, i.e. vtable offset `+0xD4`
/// - Reach: `vcall(object, 0xD4)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
pub unsafe fn noop_80067230() {}

// ---------------------------------------------------------------------------
// 0x80067240 - table slot 53 (vtable +0xDC): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// The table lists this stub before slot 52 even though its address is lower;
/// [`noop_80067250`] is slot 52.
///
/// # Original (untabled)
/// - Address: `0x80067240`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80067250`)
/// - Table: slot 53 of `0x80323D40`, i.e. vtable offset `+0xDC`
/// - Reach: `vcall(object, 0xDC)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
pub unsafe fn noop_80067240() {}

// ---------------------------------------------------------------------------
// 0x80067250 - table slot 52 (vtable +0xD8): empty virtual hook
// ---------------------------------------------------------------------------

/// Empty virtual hook: `bclr 20,0` and nothing else.
///
/// # Original (untabled)
/// - Address: `0x80067250`, 4 B (one `bclr`; twelve zero bytes up to
///   `0x80067260`, the `0x80377A04` getter)
/// - Table: slot 52 of `0x80323D40`, i.e. vtable offset `+0xD8`
/// - Reach: `vcall(object, 0xD8)` through the actor's `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
pub unsafe fn noop_80067250() {}

// ===========================================================================
// Wave 269 lane F: three `daEnLkuriboBase_c` vtable bodies in the 0x8004 band
// ===========================================================================
//
// The table these bodies belong to is decoded in `src/ui/hud.rs` under the
// same wave header: header `0x8030533C` (two zero words), 169-slot method
// array `0x80305344..0x803055E4`, installed at object `+0x60` by the two
// `d_enemiesNP` constructors `0x80ACD9A0` and `0x80ACE540`. The `0x8004xxxx`
// band is owned by this module (wave-254/268 arbitration), so the three
// untabled player-band targets live here.

/// `0x80429F10` (`r13 - 0x5770`): the scene manager pointer.
pub(crate) const F269_SCENE_80429F10: usize = 0x8042_9F10;

/// `0x8035418C`: the `daNetEnemy_c::StateID_NetWait` descriptor node.
pub(crate) const F269_STATE_NET_WAIT: usize = 0x8035_418C;

/// `0x803541CC`: the `daNetEnemy_c::StateID_NetMove` descriptor node.
pub(crate) const F269_STATE_NET_MOVE: usize = 0x8035_41CC;

/// `0x80064F50(actor, 0)`: shared actor completion hook.
pub(crate) const F269_FN_80064F50: usize = 0x8006_4F50;

/// Net-state contact handler: probes the `+0x394` sub-object for the
/// `NetWait`/`NetMove` descriptors and overrides the `+0xD4` vtable slot when
/// neither matches.
///
/// # Original (untabled)
/// - Address: `0x80044960`, 336 B (ends at the `blr` at `0x80044AAC`; two zero
///   words follow up to `0x80044AB0`, the four-byte `blr` stub at that entry)
/// - Table: slot 6 of `0x8030533C` (header; method array `0x80305344`), word
///   `0x8030535C`, offset `+0x20` from the header (`+0x18` from the array)
/// - Reach: `vcall(actor, 0x18)` through the `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// The two descriptors are the ones built by
/// [`crate::boot::init_tables::install_two_states_80044c70`] (`StateID_NetWait` at
/// `0x8035418C`, `StateID_NetMove` at `0x803541CC`). The body first checks the
/// scene gate `+0x164` and the actor byte `+0x390`, then asks the `+0x394`
/// sub-object (virtual `+0x28`, then `+0x14` on the returned node) whether it
/// is in either net state. Only when both probes answer zero does it push the
/// state selected by `+0x524` through `+0x60 -> +0xD4`.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Returns
/// Always `1` (the shared tail ends with `li r3,1`).
///
/// # Side effects
/// Six virtual calls and the shared completion call `0x80064F50`.
///
/// # Safety
/// `this + 0x394` must hold a live node whose `+0x28` slot returns another
/// live node with a `+0x14` slot; `0x80429F10` must hold a live scene.
///
/// # Confidence
/// high - both probe sequences, the `r31` match latch, the `+0x524` selector
/// and the three trailing calls are literal.
pub unsafe fn net_state_probe_and_override_80044960(this: usize) -> u32 {
    let scene = platform::read_u32(F269_SCENE_80429F10) as usize;
    // observed: both gates branch to the shared tail at `0x80044A60`, they do
    // not return early - the tail still runs. The scene gate skips the probes
    // when `+0x164 == 0` (`bc 12,2`), and `+0x390` skips them when non-zero.
    let skip = PlUnk80429f10::at(scene).unk_164() == 0
        || platform::read_u8(this + DActor::OFFSET_UNK_390) != 0;

    let holder = this + 0x394;
    if !skip {
        let mut matched = true;

        let probe = platform::call1(
            platform::read_u32(platform::read_u32(holder) as usize + 0x28) as usize,
            holder as u32,
        ) as usize;
        let check = platform::read_u32(platform::read_u32(probe) as usize + 0x14) as usize;
        if platform::call2(check, probe as u32, F269_STATE_NET_WAIT as u32) == 0 {
            let probe = platform::call1(
                platform::read_u32(platform::read_u32(holder) as usize + 0x28) as usize,
                holder as u32,
            ) as usize;
            let check = platform::read_u32(platform::read_u32(probe) as usize + 0x14) as usize;
            if platform::call2(check, probe as u32, F269_STATE_NET_MOVE as u32) == 0 {
                matched = false;
            }
        }

        if !matched {
            let state = if PlUnk80044960::at(this).unk_524() != 0 {
                F269_STATE_NET_MOVE
            } else {
                F269_STATE_NET_WAIT
            };
            let setter = platform::read_u32(platform::read_u32(this + DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
            platform::call2(setter, this as u32, state as u32);
        }
    }

    let stop = platform::read_u32(platform::read_u32(holder) as usize + 0x10) as usize;
    platform::call1(stop, holder as u32);
    let finish = platform::read_u32(platform::read_u32(this + DActor::OFFSET_VPTR) as usize + 0x29C) as usize;
    platform::call1(finish, this as u32);
    platform::call2(F269_FN_80064F50, this as u32, 0);
    // observed: `0x80044A98: li r3,1` - the shared tail always answers 1.
    1
}

/// Runs the actor's `+0x298` hook and, while the scene gate is clear, the
/// `+0x394 -> +0x2C` probe with its result forwarded to `+0x60 -> +0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80044AF0`, 116 B (ends at the `blr` at `0x80044B60`; three
///   zero words, the four-byte `blr` at `0x80044B70`, then three more zero
///   words up to `0x80044B80`)
/// - Table: slot 159 of `0x8030533C` (header; method array `0x80305344`), word
///   `0x803055C0`, offset `+0x284` from the header (`+0x27C` from the array)
/// - Reach: `vcall(actor, 0x27C)` through the `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// Byte-identical to [`run_hook_then_forward_probe_alt_80044bf0`] at `0x80044BF0`; the two slots are the
/// same method in two vtable positions.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls and, when `scene + 0x164 == 0`, one probe virtual call
/// plus one state setter.
///
/// # Safety
/// `this + 0x60` and `this + 0x394` must hold live vtables; the scene pointer
/// must be live.
///
/// # Confidence
/// high - the gate, the `+0x2C` probe and the `+0xD4` forward are literal.
pub unsafe fn run_hook_then_forward_probe_80044af0(this: usize) {
    let first = platform::read_u32(platform::read_u32(this + DActor::OFFSET_VPTR) as usize + 0x298) as usize;
    platform::call1(first, this as u32);

    let scene = platform::read_u32(F269_SCENE_80429F10) as usize;
    if PlUnk80429f10::at(scene).unk_164() == 0 {
        let value = platform::call1(
            PlUnk80044960Unk394::at(crate::game::layouts::PlUnk80044960::at(this as usize).unk_394() as usize).unk_2c() as usize,
            (this + 0x394) as u32,
        );
        let setter = platform::read_u32(platform::read_u32(this + DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
        platform::call2(setter, this as u32, value);
    }
}

/// Second vtable position of [`run_hook_then_forward_probe_80044af0`] with a byte-identical stream.
///
/// # Original (untabled)
/// - Address: `0x80044BF0`, 116 B (ends at the `blr` at `0x80044C60`; three
///   zero words follow up to `0x80044C70`, the tabled
///   [`crate::boot::init_tables::install_two_states_80044c70`])
/// - Table: slot 162 of `0x8030533C` (header; method array `0x80305344`), word
///   `0x803055CC`, offset `+0x290` from the header (`+0x288` from the array)
/// - Reach: `vcall(actor, 0x288)` through the `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// The instruction words are identical to [`run_hook_then_forward_probe_80044af0`] (all 29 words,
/// including the `+0x298`, `+0x2C` and `+0xD4` offsets); only the vtable slot
/// differs.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`run_hook_then_forward_probe_80044af0`].
///
/// # Safety
/// Same as [`run_hook_then_forward_probe_80044af0`].
///
/// # Confidence
/// high - byte-identical twin, checked against `work/dol/main.elf`.
pub unsafe fn run_hook_then_forward_probe_alt_80044bf0(this: usize) {
    let first = platform::read_u32(platform::read_u32(this + DActor::OFFSET_VPTR) as usize + 0x298) as usize;
    platform::call1(first, this as u32);

    let scene = platform::read_u32(F269_SCENE_80429F10) as usize;
    if PlUnk80429f10::at(scene).unk_164() == 0 {
        let value = platform::call1(
            PlUnk80044960Unk394::at(crate::game::layouts::PlUnk80044960::at(this as usize).unk_394() as usize).unk_2c() as usize,
            (this + 0x394) as u32,
        );
        let setter = platform::read_u32(platform::read_u32(this + DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
        platform::call2(setter, this as u32, value);
    }
}


// ===========================================================================
// Wave 270 lane A: the last `daEnLkuriboBase_c` bodies in the 0x8004 band
// ===========================================================================
//
// Same 169-slot table as the section in `src/ui/hud.rs`: header `0x8030533C`,
// method array `0x80305344..0x803055E4`, installed at object `+0x60` by the
// two `d_enemiesNP` constructors `0x80ACD9A0` and `0x80ACE540`.

/// `0x80095950`: callback installed at `+0x184` by [`flip_side_and_reverse_speed_80044b90`]; the shared
/// transform-commit handler.
pub(crate) const F270_FN_80095950: usize = 0x8009_5950;

/// `0x8042BB18` (`lis r4,0x8043` / `addi r4,r4,-17640`): `u8[2]` variant table,
/// `{1, 2}`.
pub(crate) const F270_TABLE_U8_8042BB18: usize = 0x8042_BB18;

/// `0x8042BB20` (`lis r5,0x8043` / `addi r5,r5,-17632`): `f32[2]` vertical
/// table, `{1500.0, -2500.0}`.
pub(crate) const F270_TABLE_F32_8042BB20: usize = 0x8042_BB20;

/// Empty `+0x278` slot of the table: returns immediately.
///
/// # Original (untabled)
/// - Address: `0x80044AD0`, 4 B (one `bclr 20,0`; three zero words follow up to
///   `0x80044AE0`)
/// - Table: slot 158 of `0x8030533C` (header; method array `0x80305344`), word
///   `0x803055BC`, offset `+0x280` from the header (`+0x278` from the array)
/// - Reach: `vcall(actor, 0x278)` through the `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
pub unsafe fn noop_80044ad0() {}

/// Empty `+0x280` slot of the table: returns immediately.
///
/// # Original (untabled)
/// - Address: `0x80044AE0`, 4 B (one `bclr 20,0`; three zero words follow up to
///   `0x80044AF0`, the untabled [`run_hook_then_forward_probe_80044af0`])
/// - Table: slot 160 of `0x8030533C` (header; method array `0x80305344`), word
///   `0x803055C4`, offset `+0x288` from the header (`+0x280` from the array)
/// - Reach: `vcall(actor, 0x280)` through the `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// None are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - the single word is literal and returns immediately.
pub unsafe fn noop_80044ae0() {}

/// Clears the `+0x184` transform callback.
///
/// # Original (untabled)
/// - Address: `0x80044B80`, 12 B (`li r0,0`; `stw r0,0x184(r3)`; `blr`; one
///   zero word follows up to `0x80044B90`)
/// - Table: slot 161 of `0x8030533C` (header; method array `0x80305344`), word
///   `0x803055C8`, offset `+0x28C` from the header (`+0x284` from the array)
/// - Reach: `vcall(actor, 0x284)` through the `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// # Arguments
/// - `this`: the `daEnLkuriboBase_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0` to `+0x184`.
///
/// # Safety
/// `this + 0x184` must be writable.
///
/// # Confidence
/// high - the zero and the store offset are literal.
pub unsafe fn set_unk_184_80044b80(this: usize) {
    DActor::at(this as usize).cc().set_unk_3c(0);
}

/// Flips the Koopa's two variant bytes and arms the `0x80095950` transform
/// commit callback.
///
/// # Original (untabled)
/// - Address: `0x80044B90`, 92 B (ends at the `blr` at `0x80044BE8`; one zero
///   word follows up to `0x80044BF0`, the untabled twin [`run_hook_then_forward_probe_alt_80044bf0`])
/// - Table: slot 163 of `0x8030533C` (header; method array `0x80305344`), word
///   `0x803055D0`, offset `+0x294` from the header (`+0x28C` from the array)
/// - Reach: `vcall(actor, 0x28C)` through the `+0x60` vtable
/// - Not in `functions.tsv`; no Ghidra export
///
/// observed: `lbz r0,0x391(r3)` / `xori r8,r0,1` and `lbz r6,0x348(r3)` /
/// `xori r7,r6,1` produce the two flipped bytes; `rlwinm r6,r8,2,0,29` makes
/// the float index and `lfsx f1,r5,r6` reads the `f32[2]` table, while
/// `lbzx r0,r4,r8` reads the `u8[2]` table.
/// observed: `fc000050` is `fneg f0,f0` on `+0xE8`; the `+0x184` store is the
/// literal `0x80095950`.
///
/// # Arguments
/// - `this`: the `daEnLkuriboBase_c` actor; `+0x391` and `+0x348` are the two
///   flipping variant bytes, `+0xB4` the position z, `+0xE8` the negated
///   scale, `+0x1E7`/`+0x2D1` the two byte copies.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six stores and the `+0x184` callback install.
///
/// # Safety
/// All eight fields must be writable.
///
/// # Confidence
/// high - both table reads, the index derivation, the negation and every store
/// are literal.
pub unsafe fn flip_side_and_reverse_speed_80044b90(this: usize) {
    let index = platform::read_u8(this + DActor::OFFSET_UNK_391) ^ 1;
    let other = DActor::at(this as usize).facing() ^ 1;
    let value = platform::read_f32(F270_TABLE_F32_8042BB20 + index as usize * 4);
    let byte = platform::read_u8(F270_TABLE_U8_8042BB18 + index as usize);
    let negated = -DBaseActor::at(this as usize).speed().x();

    platform::write_u8(this + DActor::OFFSET_UNK_391, index);
    DActor::at(this as usize).set_facing(other);
    DBaseActor::at(this as usize).pos().set_z(value);
    DBaseActor::at(this as usize).speed().set_x(negated);
    DActor::at(this as usize).cc().set_unk_9f(byte);
    DActor::at(this as usize).cc().set_unk_3c(F270_FN_80095950 as u32);
    DActor::at(this as usize).bc().set_unk_e5(byte);
}

// ===========================================================================
// Wave 274 lane E - the hit-test / track-release frame handler
// ===========================================================================

/// Frame handler: hit-test with no skip flags, else release the `+0x4E4`
/// track.
///
/// [`d_actor_actor_scr_out_check`] is called with `flags = 0`, so all three of its gates run.
/// A hit returns `1` immediately. On a miss the body tail-runs
/// [`execute_80045b10`], which releases the animation track and also returns `1`;
/// the caller therefore always sees `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80045600`.
/// - Extent: `0x80045600..0x80045648` (72 bytes, 16 instructions), ending at the
///   `blr` at `0x80045644`; one zero word precedes it at `0x800455FC` and two
///   follow before the next body at `0x80045650`.
/// - Reach: no `b` or `bl` in the executable segments targets it; no data word
///   names it.
/// - Table: none.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `li r4,0`; `stw r0,0x14(r1)`;
///   `stw r31,0xC(r1)`; `mr r31,r3`; `bl 0x80064F50`;
///   `cmpi cr0,0,r3,0`; `bc 12,2` (`beq`) to the release arm; `li r3,1`;
///   `b` to the epilogue; `mr r3,r31`; `bl 0x80045B10`; epilogue;
///   `4E800020 bclr 20,0` (blr).
///
/// # Arguments
/// - `this`: gameplay actor with the two hit boxes and the `+0x4E4` track.
///
/// # Returns
/// `1` on both paths.
///
/// # Side effects
/// On a miss, releases the track through [`execute_80045b10`].
///
/// # Safety
/// Same contract as [`d_actor_actor_scr_out_check`] and [`execute_80045b10`].
///
/// # Confidence
/// high - the zero flag argument, the branch polarity and both callees are
/// literal.
pub unsafe fn check_screen_out_else_execute_pipe_80045600(this: usize) -> u32 {
    if d_actor_actor_scr_out_check(this, 0) != 0 {
        return 1;
    }
    execute_80045b10(this)
}

// ===========================================================================
// 0x80046E00, 0x80059030 -- the cue-group per-frame apply and fire entries
//                             (Wave 274 lane D, `_D274`, manual)
// ===========================================================================
//
// **What lives here.** Two untabled player-band bodies that operate on the same
// six-slot JAS cue group the audio module owns: `0x80046E00` is slot 6 and
// `0x80059030` is slot 9 of the vtable `0x8032E040` (header `0x8032E038`).
// The group layout is documented in [`crate::game::worldmap::wm_effect_pool_init`]:
// count at `+0x54`, six eight-byte `{handle, weight}` slots at `+0x74`, level
// record at `+0x64`, and the position pair at `+0xA4`/`+0xA8`.
//
// `0x80059030` is a direct sibling of [`nm_snd_object_4_start_sound`] (first free slot +
// `0x8027B160`) and [`nm_snd_object_4_hold_sound`] (identity match + `0x8027B1C0`); it differs
// only in the attach entry point (`0x8027B270`) and in returning the slot.
// `0x80046E00` is the per-frame apply pass over the occupied slots.

/// `0x8019ECE0` - fills the four-word level record through `0x8019EDB0`.
pub(crate) const D274_LEVEL_RECORD_8019ECE0: usize = 0x8019_ECE0;
/// `0x80196660` - reads the cue kind/flags for one object id.
pub(crate) const D274_CUE_KIND_80196660: usize = 0x8019_6660;
/// `0x80267420` - applies one single-precision level with a duration word.
pub(crate) const D274_VOICE_LEVEL_80267420: usize = 0x8026_7420;
/// `0x80267390` - applies one integer level/offset word.
pub(crate) const D274_VOICE_WORD_80267390: usize = 0x8026_7390;
/// `0x802674C0` - applies the pan/volume single-precision level.
pub(crate) const D274_VOICE_PAN_802674C0: usize = 0x8026_74C0;
/// `0x80275780` - fills the eight-word status record for one cue id.
pub(crate) const D274_STATUS_80275780: usize = 0x8027_5780;
/// `0x8027B270` - the bare fire/attach call used by `0x80059030`.
pub(crate) const D274_SLOT_FIRE_8027B270: usize = 0x8027_B270;

/// Calls a helper shaped `(f32, u32)`.
///
/// # Safety
/// `addr` must be a PowerPC routine with that argument shape.
#[inline]
pub(crate) unsafe fn d274_call_f32_1(addr: usize, value: f32, first: u32) {
    let call = crate::platform::guest_fn!(addr, fn(f32, u32));
    call(value, first);
}

/// Calls a helper shaped `(f32, u32, u32)`.
///
/// # Safety
/// `addr` must be a PowerPC routine with that argument shape.
#[inline]
pub(crate) unsafe fn d274_call_f32_2(addr: usize, value: f32, first: u32, second: u32) {
    let call = crate::platform::guest_fn!(addr, fn(f32, u32, u32));
    call(value, first, second);
}

/// Applies the frame's level record to the first non-empty cue group.
///
/// The two words at `levels` are copied to `+0xA4`/`+0xA8`. The routine then
/// looks for the first of the four voice groups (`+0x08`, `+0x18`, `+0x28`,
/// `+0x38`) whose count is positive, fills that group's four-word level record
/// from `+0x5C` through `0x8019ECE0`, and walks its `+0x74` slots:
///
/// * `flags & 1` re-applies the first level unconditionally; otherwise it is
///   applied only while the sound object is in state `3` (or state `2` with
///   `+0x10 == 3`);
/// * `flags & 8` reads the eight-word status record and applies its fourth word
///   through `0x80267390`, adding the signed bias at `+0x68` when that bias is
///   negative;
/// * `flags & 2` applies the fourth level word through `0x802674C0`.
///
/// Three of the four test instructions follow the same `rlwinm.` bit form, so
/// `flags` is a plain mask. The shipped body also evaluates `nor r3,r29,r3` once
/// and never reads the result; that dead value is not reproduced.
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row for `0x80046E00`.
/// - Extent: `0x80046E00..0x80046FBC` (444 bytes, 111 instructions), ending at
///   the `bclr` which is the last word before [`da_pl_base_post_execute`].
/// - Table: slot 6, word `0x8032E058`.
/// - Evidence: `work/wave274/d_dis.txt`.
///
/// # Arguments
/// - `this`: cue group.
/// - `levels`: two-float source block copied to `+0xA4`/`+0xA8`.
/// - `flags`: apply mask. `// inferred:` the shipped body only ever reads this
///   register (`r29`) and never writes it, so it is modelled as a hidden third
///   argument; the dispatcher that installs the vtable must seed it.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two stores, one level-record fill and up to three calls per occupied slot.
///
/// # Safety
/// `this` must cover `+0xAC`, every non-null handle must expose `+0x9C`, and
/// `0x80196660`, `0x8019ECE0`, `0x80267420`, `0x80267390`, `0x802674C0` must be
/// callable.
///
/// # Confidence
/// medium-high - every guard, bit test, call and store is literal. The `r29`
/// hidden argument and the `+0x68` bias role are inferred.
pub unsafe fn apply_levels_to_first_nonempty_group_80046e00(this: usize, levels: usize, _flags: u32) {
    NMSndObject::at(this).set_unk_a4(ActUnk800464f0Levels::at(levels).unk_0());
    NMSndObject::at(this).set_unk_a8(ActUnk800464f0Levels::at(levels).unk_4());

    let mut group = 0u32;
    while group < 4 {
        if platform::read_i32(this + group as usize * 0x10 + crate::game::layouts::NMSndObject::OFFSET_UNK_8) <= 0 {
            group += 1;
            continue;
        }

        platform::call4(
            D274_LEVEL_RECORD_8019ECE0,
            crate::game::layouts::NMSndObject::at(this as usize).unk_5c(),
            (this + 0x64) as u32,
            (this + 0xA4) as u32,
            0,
        );

        let system = platform::read_u32(W18_UI_8042A488) as usize;
        let count = NMSndObject::at(this).unk_54();
        let mut index = 0u32;
        while index < count {
            let slot = this + index as usize * 8 + crate::game::layouts::NMSndObject::OFFSET_UNK_74;
            let handle = ActUnk800464f0Slot::at(slot).unk_0();
            if handle != 0 {
                // `nor r29,r3,r3` at 0x80046E8C: the cue-kind bitmask enters the
                // body negated; every `flags & N` test below reads a bit of it.
                let mask = !platform::call2(
                    D274_CUE_KIND_80196660,
                    system as u32,
                    PlUnkSnd9c::at(handle as usize).unk_9c(),
                );

                let sound = platform::read_u32(W74_SOUND_8042A4A8) as usize;
                let state = PlUnk8042a4a8::at(sound).unk_14();
                let in_audible_state =
                    state == 3 || (state == 2 && PlUnk8042a4a8::at(sound).unk_10() == 3);
                if mask & 1 != 0 || in_audible_state {
                    d274_call_f32_2(
                        D274_VOICE_LEVEL_80267420,
                        NMSndObject::at(this).unk_64(),
                        handle,
                        0,
                    );
                }

                if mask & 8 != 0 {
                    let owner = PlUnk8042a488::at(system).unk_100();
                    let mut record = crate::platform::GuestLocal::new( [0u32; 8]);
                    platform::call3(
                        D274_STATUS_80275780,
                        owner,
                        PlUnkSnd9c::at(handle as usize).unk_9c(),
                        record.as_mut_ptr() as u32,
                    );
                    let bias = (crate::game::layouts::NMSndObject::at(this as usize).unk_68() as i32);
                    let value = if bias < 0 {
                        bias.wrapping_add(record[3] as i32)
                    } else {
                        record[3] as i32
                    };
                    platform::call2(D274_VOICE_WORD_80267390, handle, value as u32);
                }

                if mask & 2 != 0 {
                    d274_call_f32_1(D274_VOICE_PAN_802674C0, NMSndObject::at(this).unk_70(), handle);
                }
            }
            index += 1;
        }
        return;
    }
}

/// Fires a cue into the first free slot and returns that slot.
///
/// The scan and the `1.0` weight are identical to [`nm_snd_object_4_start_sound`]; the attach
/// uses `0x8027B270` instead of `0x8027B160`, and only a non-null handle after
/// the attach triggers the [`crate::audio::ax::nm_snd_object_base_send_remote`] link. Unlike the
/// two sibling inserters this body returns the slot address, and returns `0`
/// when the array is full or the attach stored nothing.
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row for `0x80059030`.
/// - Extent: `0x80059030..0x80059114` (228 bytes, 57 instructions), ending at
///   the `bclr`; three zero words follow.
/// - Table: slot 9, word `0x8032E064`.
/// - Evidence: `work/wave274/d_dis.txt`.
///
/// # Arguments
/// - `this`: cue group; count at `+0x54`, slots at `+0x74`.
/// - `id`: cue id attached to the slot.
/// - `param_3`: value word forwarded to the link.
///
/// # Returns
/// The slot address on success, `0` otherwise.
///
/// # Side effects
/// One weight store, one attach and at most one link.
///
/// # Safety
/// `this` must be live with a writable `count * 8` byte slot array.
///
/// # Confidence
/// high - the scan, the `1.0` (`r2 - 0x780C`) weight, the attach, both null
/// tests and the slot return are literal.
pub unsafe fn fire_cue_first_free_slot_80059030(this: usize, id: u32, param_3: u32) -> u32 {
    let count = NMSndObject::at(this).unk_54();
    let mut slot = 0usize;
    let mut index = 0u32;
    while index < count {
        let base = this + index as usize * 8;
        if NMSndObject::at(base).unk_74() == 0 {
            NMSndObject::at(base).set_unk_78(W87_ONE_8042B874.to_bits());
            slot = base + crate::game::layouts::NMSndObject::OFFSET_UNK_74;
            break;
        }
        index += 1;
    }

    if slot == 0 {
        return 0;
    }
    platform::call4(
        D274_SLOT_FIRE_8027B270,
        this as u32,
        slot as u32,
        id,
        0,
    );
    if ActUnk80059030Slot::at(slot as usize).unk_0() == 0 {
        return 0;
    }
    platform::call4(
        W103_EFFECT_LINK_80197400,
        this as u32,
        slot as u32,
        id,
        param_3,
    );
    slot as u32
}

// ===========================================================================
// 0x800464F0, 0x80046570, 0x80058910, 0x80058A00, 0x80058C10, 0x80058D60 -
//          player cue-group members (Wave 275 lane D, `_D275`, manual)
// ===========================================================================
//
// **What lives here.** Six untabled player-band bodies from the member-vtable
// cluster around `0x80308A08` (header `0x80308A00`) and `0x80308A48` (header
// `0x80308A40`). `0x800464F0` and `0x80046570` are the slot-0 deleting
// destructors of the two tables; the other four are the row publishers of
// slots 7, 8, 10 and 11. The group layout is the JAS cue group documented in
// [`crate::game::worldmap::wm_effect_pool_init`]: count at `+0x54`, six
// `{handle, weight}` rows at `+0x74`, `1.0` default at `+0x78`, `+0x9C`
// identity word on every live handle.
//
// **Adjacent strings.** The nearest strings after the whole run are the
// `daPlBase_c::StateID_*` names at `0x803090EB` (`None`, `Walk`, `Jump`, ...);
// the nearest before it are the `Wm_mr_*` player-motion effect names at
// `0x80308000`. There is no RTTI word and no class-name string for these
// tables, so the concrete C++ name stays unknown; the data says this is the
// `daPlBase_c` cue-group family.
//
// **Sibling bodies.** The same publishers already exist for the world-map and
// player cue tables: [`nm_snd_object_4_start_sound`] (first free + `0x8027B160`),
// [`nm_snd_object_4_hold_sound`] (identity match + `0x8027B1C0`),
// [`crate::audio::ax::publish_cue_first_free_80197650`] / [`publish_cue_first_free_kind1_801978f0`] (first free + kind-`1`)
// and [`crate::audio::ax::publish_cue_reuse_and_post_80197ce0`] (identity match + cue post). The
// bodies below are their player-table twins; the row scan is copied rather than
// shared because each one returns the row address and carries its own
// `+0x9C`/attach combination.
//
// **Frame helpers.** `0x80058A00` and `0x80058D60` open with
// `addi r11,r1,K; bl 0x802DCD74` and close with `bl 0x802DCDC0`, the
// CodeWarrior `_savegpr_27`/`_restgpr_27` helpers. They are omitted; `r3`/`r4`
// still hold `this`/`id` after the save.
//
// **Control flow.** `bcctrl` and conditional `bclr`/`bc` have a fall-through
// successor; only an unconditional `b` with link clear ends a path. Extents
// were measured with that rule (`work/wave275/d_dis.txt`).

/// `0x80275770` - returns the cue kind for one id.
pub(crate) const D275_CUE_KIND_80275770: usize = 0x8027_5770;
/// `0x80272C40` - builds a temporary kind-`1` wrapper around a row.
pub(crate) const D275_WRAP_80272C40: usize = 0x8027_2C40;
/// `0x80272A10` - applies one control word to a kind-`1` wrapper.
pub(crate) const D275_WRAP_APPLY_80272A10: usize = 0x8027_2A10;
/// `0x80272D40` - releases the temporary kind-`1` wrapper.
pub(crate) const D275_WRAP_FREE_80272D40: usize = 0x8027_2D40;
/// `0x802DCA98` - unregisters the six-element callback-pair array.
pub(crate) const D275_RELEASE_PAIR_802DCA98: usize = 0x802D_CA98;
/// `0x80197380` - releases the embedded cue object.
pub(crate) const D275_CUE_OBJECT_DTOR_80197380: usize = 0x8019_7380;
/// `0x802B9280` - frees an allocation.
pub(crate) const D275_FREE_802B9280: usize = 0x802B_9280;
/// `0x80046490` - callback registered at `+0x74` by the constructor.
pub(crate) const D275_CALLBACK_80046490: usize = 0x8004_6490;

/// Deletes a cue-group object, releasing `+0x74` and the embedded cue object.
///
/// If `this` is null the body returns immediately. Otherwise it unregisters the
/// six callback pairs at `+0x74` through `0x802DCA98(+0x74, 0x80046490, 8, 6)`,
/// releases the embedded cue object with `0x80197380(this, 0)`, and, when the
/// caller's size word is positive, hands the storage to `0x802B9280`. `this` is
/// returned unchanged.
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row for `0x800464F0`.
/// - Extent: `0x800464F0..0x80046564` (116 bytes, 29 instructions), ending at
///   the `bclr`; three zero words follow.
/// - Table: slot 0, word `0x80308A48` (header `0x80308A40`).
/// - Evidence: `work/wave275/d_dis.txt`.
///
/// # Arguments
/// - `this`: object to tear down.
/// - `size`: when positive, the storage is released by `0x802B9280`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Unregisters six callback pairs, releases the cue object, and may free.
///
/// # Safety
/// `this` must be null or a live object of at least `0xAC` bytes.
///
/// # Confidence
/// high - the guard, both calls, the conditional free and `mr r3,r30` are
/// literal; the body is byte-for-byte the same shape as
/// [`crate::game::stage::snd_objct_emy_destruct`] for a smaller object.
pub unsafe fn cue_group_delete_800464f0(this: usize, size: i32) -> usize {
    if this != 0 {
        platform::call4(
            D275_RELEASE_PAIR_802DCA98,
            (this + 0x74) as u32,
            D275_CALLBACK_80046490 as u32,
            8,
            6,
        );
        platform::call2(D275_CUE_OBJECT_DTOR_80197380, this as u32, 0);
        if size > 0 {
            platform::call1(D275_FREE_802B9280, this as u32);
        }
    }
    this
}

/// Second copy of the cue-group deleting destructor at [`cue_group_delete_800464f0`].
///
/// The body is the same guard / release / free sequence. The shipped code
/// re-tests `this` twice more before the release (`cmpi r3,0` plus the same
/// `beq` at `0x80046594` and `0x80046598`); both tests are dead because `r3` is
/// still the already-checked `this`, so they are not reproduced.
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row for `0x80046570`.
/// - Extent: `0x80046570..0x800465EC` (124 bytes, 31 instructions), ending at
///   the `bclr`; one zero word follows.
/// - Table: slot 0, word `0x80308A08` (header `0x80308A00`).
/// - Evidence: `work/wave275/d_dis.txt`.
///
/// # Arguments
/// Same as [`cue_group_delete_800464f0`].
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Same as [`cue_group_delete_800464f0`].
///
/// # Safety
/// Same as [`cue_group_delete_800464f0`].
///
/// # Confidence
/// high - every instruction is shared with [`cue_group_delete_800464f0`] except the two same
/// target, always-false re-tests; the free uses the same `0x802B9280`.
pub unsafe fn cue_group_delete_copy_80046570(this: usize, size: i32) -> usize {
    if this != 0 {
        // observed: two additional `cmpi cr0,0,r3,0; beq` pairs at 0x80046594
        // and 0x80046598 repeat the null test and always fall through.
        platform::call4(
            D275_RELEASE_PAIR_802DCA98,
            (this + 0x74) as u32,
            D275_CALLBACK_80046490 as u32,
            8,
            6,
        );
        platform::call2(D275_CUE_OBJECT_DTOR_80197380, this as u32, 0);
        if size > 0 {
            platform::call1(D275_FREE_802B9280, this as u32);
        }
    }
    this
}

/// Fires a cue into the first free row and returns that row.
///
/// The scan and the `1.0` default are identical to [`nm_snd_object_4_start_sound`]; the attach
/// uses `0x8027B160` and only a non-null handle after it triggers the
/// [`crate::audio::ax::nm_snd_object_base_send_remote`] link. Returns `0` when the array is full
/// or the attach stored nothing.
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row for `0x80058910`.
/// - Extent: `0x80058910..0x800589F4` (228 bytes, 57 instructions), ending at
///   the `bclr`; three zero words follow.
/// - Table: slot 7, word `0x80308A64` (header `0x80308A40`).
/// - Evidence: `work/wave275/d_dis.txt`.
///
/// # Arguments
/// - `this`: cue group; count at `+0x54`, rows at `+0x74`.
/// - `id`: cue id attached to the row.
/// - `param_3`: value word forwarded to the link.
///
/// # Returns
/// The row address on success, `0` otherwise.
///
/// # Side effects
/// One weight store, one attach and at most one link.
///
/// # Safety
/// `this` must be live with a writable `count * 8` byte row array.
///
/// # Confidence
/// high - the scan, the `1.0` (`r2 - 0x780C`) weight, the attach, both null
/// tests and the `mr r3,r31` return are literal.
pub unsafe fn fire_cue_first_free_row_80058910(this: usize, id: u32, param_3: u32) -> u32 {
    let count = NMSndObject::at(this).unk_54();
    let mut slot = 0usize;
    let mut index = 0u32;
    while index < count {
        let base = this + index as usize * 8;
        if NMSndObject::at(base).unk_74() == 0 {
            NMSndObject::at(base).set_unk_78(W87_ONE_8042B874.to_bits());
            slot = base + crate::game::layouts::NMSndObject::OFFSET_UNK_74;
            break;
        }
        index += 1;
    }

    if slot == 0 {
        return 0;
    }
    platform::call4(
        W103_SLOT_ATTACH_8027B160,
        this as u32,
        slot as u32,
        id,
        0,
    );
    if ActUnk800464f0Slot::at(slot as usize).unk_0() == 0 {
        return 0;
    }
    platform::call4(
        W103_EFFECT_LINK_80197400,
        this as u32,
        slot as u32,
        id,
        param_3,
    );
    slot as u32
}

/// Reuses a row carrying `id`, else takes the first free one, then fires it.
///
/// This is the reuse twin of [`fire_cue_first_free_row_80058910`]: identity match at `+0x9C`, the
/// same `1.0` default scan, attach through `0x8027B1C0`, and the
/// [`crate::audio::ax::nm_snd_object_base_send_remote`] link. It has no kind-`1` tail.
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row for `0x80058C10`.
/// - Extent: `0x80058C10..0x80058D54` (324 bytes, 81 instructions), ending at
///   the `bclr`; three zero words follow.
/// - Table: slot 8, word `0x80308A68` (header `0x80308A40`).
/// - Evidence: `work/wave275/d_dis.txt`.
///
/// # Arguments
/// - `this`: cue group.
/// - `id`: cue id used for the identity match and the attach.
/// - `param_3`: value word forwarded to the link.
///
/// # Returns
/// The row address on success, `0` otherwise.
///
/// # Side effects
/// One weight store, one attach and at most one link.
///
/// # Safety
/// Every non-zero handle in the row array must expose a readable `+0x9C`.
///
/// # Confidence
/// medium-high - both scans, the attach entry point and the return are literal;
/// the `+0x9C` identity role is inferred from the comparison.
pub unsafe fn fire_cue_reuse_or_first_free_80058c10(this: usize, id: u32, param_3: u32) -> u32 {
    let count = NMSndObject::at(this).unk_54();
    let mut slot = 0usize;

    let mut entry = this;
    let mut remaining = count;
    while remaining != 0 {
        let handle = NMSndObject::at(entry as usize).unk_74();
        if handle != 0 && id == PlUnkSnd9c::at(handle as usize).unk_9c() {
            slot = entry + 0x74;
            break;
        }
        entry += 8;
        remaining -= 1;
    }

    if slot == 0 {
        let mut index = 0u32;
        while index < count {
            let base = this + index as usize * 8;
            if NMSndObject::at(base).unk_74() == 0 {
                NMSndObject::at(base).set_unk_78(W87_ONE_8042B874.to_bits());
                slot = base + crate::game::layouts::NMSndObject::OFFSET_UNK_74;
                break;
            }
            index += 1;
        }
    }

    if slot == 0 {
        return 0;
    }
    platform::call4(
        W103_SLOT_ATTACH_8027B1C0,
        this as u32,
        slot as u32,
        id,
        0,
    );
    if ActUnk80058c10Slot::at(slot as usize).unk_0() == 0 {
        return 0;
    }
    platform::call4(
        W103_EFFECT_LINK_80197400,
        this as u32,
        slot as u32,
        id,
        param_3,
    );
    slot as u32
}

/// Publishes into the first free row and runs the kind-`1` tail.
///
/// After the attach and the [`crate::audio::ax::nm_snd_object_base_send_remote`] link, the body
/// reads the cue kind through `0x80275770`; for kind `1` it wraps the row with
/// `0x80272C40`, applies `param_3` through `0x80272A10(object, 0, param_3)`,
/// and releases the wrapper with `0x80272D40`.
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row for `0x80058A00`.
/// - Extent: `0x80058A00..0x80058B20` (288 bytes, 72 instructions), ending at
///   the `bclr` which is the byte before the already-translated
///   [`nm_snd_object_4_start_sound`].
/// - Table: slot 10, word `0x80308A70` (header `0x80308A40`).
/// - Evidence: `work/wave275/d_dis.txt`.
///
/// # Arguments
/// - `this`: cue group.
/// - `id`: cue id attached to the row.
/// - `param_3`: value forwarded to `0x80272A10` when the cue kind is `1`.
/// - `param_4`: value word forwarded to the link.
///
/// # Returns
/// The row address on success, `0` when full or the attach failed.
///
/// # Side effects
/// One weight store, one attach, one link and the kind-`1` wrapper trio.
///
/// # Safety
/// `this` must be live and the wrapper helpers callable.
///
/// # Confidence
/// medium - every guard and call is literal; the kind word and the wrapper's
/// `(object, 0, value)` shape are shared with
/// [`crate::audio::ax::publish_cue_first_free_kind1_801978f0`].
pub unsafe fn publish_cue_first_free_kind1_tail_80058a00(this: usize, id: u32, param_3: u32, param_4: u32) -> u32 {
    let count = NMSndObject::at(this).unk_54();
    let mut slot = 0usize;
    let mut index = 0u32;
    while index < count {
        let base = this + index as usize * 8;
        if NMSndObject::at(base).unk_74() == 0 {
            NMSndObject::at(base).set_unk_78(W87_ONE_8042B874.to_bits());
            slot = base + crate::game::layouts::NMSndObject::OFFSET_UNK_74;
            break;
        }
        index += 1;
    }

    if slot == 0 {
        return 0;
    }
    platform::call4(
        W103_SLOT_ATTACH_8027B160,
        this as u32,
        slot as u32,
        id,
        0,
    );
    if ActUnk800464f0Slot::at(slot as usize).unk_0() == 0 {
        return 0;
    }
    platform::call4(
        W103_EFFECT_LINK_80197400,
        this as u32,
        slot as u32,
        id,
        param_4,
    );

    let owner = crate::game::layouts::PlUnk8042a488::at(platform::read_u32(W18_UI_8042A488) as usize).unk_100();
    if platform::call2(D275_CUE_KIND_80275770, owner, id) == 1 {
        let mut object = crate::platform::GuestLocal::<u32>::new( 0u32);
        platform::call2(
            D275_WRAP_80272C40,
            (object.as_mut_ptr() as *mut u32) as u32,
            slot as u32,
        );
        if *object != 0 {
            platform::call3(D275_WRAP_APPLY_80272A10, *object, 0, param_3);
        }
        platform::call1(D275_WRAP_FREE_80272D40, (object.as_mut_ptr() as *mut u32) as u32);
    }
    slot as u32
}

/// Reuses a row carrying `id`, else takes the first free one, then runs the
/// kind-`1` tail.
///
/// This is [`fire_cue_reuse_or_first_free_80058c10`] plus the wrapper trio of [`publish_cue_first_free_kind1_tail_80058a00`]: identity
/// match at `+0x9C`, fallback first-free scan, attach through `0x8027B1C0`,
/// link, then `0x80272C40`/`0x80272A10`/`0x80272D40` when `0x80275770` reports
/// kind `1`.
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row for `0x80058D60`.
/// - Extent: `0x80058D60..0x80058EE0` (384 bytes, 96 instructions), ending at
///   the `bclr` which is the byte before the already-translated
///   [`nm_snd_object_4_hold_sound`].
/// - Table: slot 11, word `0x80308A74` (header `0x80308A40`).
/// - Evidence: `work/wave275/d_dis.txt`.
///
/// # Arguments
/// - `this`: cue group.
/// - `id`: cue id used for the identity match and the attach.
/// - `param_3`: value forwarded to `0x80272A10` for kind `1`.
/// - `param_4`: value word forwarded to the link.
///
/// # Returns
/// The row address, or `0` when full / attach failed.
///
/// # Side effects
/// One weight store, one attach, one link and the kind-`1` wrapper trio.
///
/// # Safety
/// `this` must be live with intact rows; the wrapper helpers callable.
///
/// # Confidence
/// medium - the scans, attach, link and wrapper are literal; the kind word and
/// wrapper argument order are shared with [`crate::audio::ax::publish_cue_reuse_kind1_80197a70`].
pub unsafe fn publish_cue_reuse_kind1_tail_80058d60(this: usize, id: u32, param_3: u32, param_4: u32) -> u32 {
    let count = NMSndObject::at(this).unk_54();
    let mut slot = 0usize;

    let mut entry = this;
    let mut remaining = count;
    while remaining != 0 {
        let handle = NMSndObject::at(entry as usize).unk_74();
        if handle != 0 && id == PlUnkSnd9c::at(handle as usize).unk_9c() {
            slot = entry + 0x74;
            break;
        }
        entry += 8;
        remaining -= 1;
    }

    if slot == 0 {
        let mut index = 0u32;
        while index < count {
            let base = this + index as usize * 8;
            if NMSndObject::at(base).unk_74() == 0 {
                NMSndObject::at(base).set_unk_78(W87_ONE_8042B874.to_bits());
                slot = base + crate::game::layouts::NMSndObject::OFFSET_UNK_74;
                break;
            }
            index += 1;
        }
    }

    if slot == 0 {
        return 0;
    }
    platform::call4(
        W103_SLOT_ATTACH_8027B1C0,
        this as u32,
        slot as u32,
        id,
        0,
    );
    if ActUnk80058c10Slot::at(slot as usize).unk_0() == 0 {
        return 0;
    }
    platform::call4(
        W103_EFFECT_LINK_80197400,
        this as u32,
        slot as u32,
        id,
        param_4,
    );

    let owner = crate::game::layouts::PlUnk8042a488::at(platform::read_u32(W18_UI_8042A488) as usize).unk_100();
    if platform::call2(D275_CUE_KIND_80275770, owner, id) == 1 {
        let mut object = crate::platform::GuestLocal::<u32>::new( 0u32);
        platform::call2(
            D275_WRAP_80272C40,
            (object.as_mut_ptr() as *mut u32) as u32,
            slot as u32,
        );
        if *object != 0 {
            platform::call3(D275_WRAP_APPLY_80272A10, *object, 0, param_3);
        }
        platform::call1(D275_WRAP_FREE_80272D40, (object.as_mut_ptr() as *mut u32) as u32);
    }
    slot as u32
}


// ---------------------------------------------------------------------------
// Wave 275 lane E - untabled gap body in the player-placement cluster (`_E275`)
// ---------------------------------------------------------------------------

/// `r13 - 0x5A54` = `0x80429C2C`: placement flag cleared after a player pass.
pub(crate) const E275_PLACEMENT_FLAG: usize = 0x8042_9C2C;

/// Repositions the players, clears the placement flag and invalidates the
/// manager's slot ids.
///
/// The body runs the shared placement pass [`da_py_mng_create_course_init`] first, then writes
/// zero to [`E275_PLACEMENT_FLAG`] and calls [`da_py_demo_mng_init_course_in`] on the manager
/// published at [`MANAGER_80429C94`], i.e. it is the "placement finished"
/// epilogue of the pass.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8005ECB0`.
/// - Extent: `0x8005ECB0..0x8005ECE0` (48 bytes, 12 instructions), ending at
///   the `blr` at `0x8005ECDC`; a stray `blr` at `0x8005ECA0` and three zero
///   words precede it, and the next body starts at `0x8005ECE0`.
/// - Reach: no `b` or `bl` in the executable segments targets it.
/// - Table: no data word names it.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `bl 0x8005EF50`; `li r0,0`; `stw r0,-0x5A54(r13)`; `lwz r3,-0x59EC(r13)`;
///   `bl 0x8005B470`; epilogue; `4E800020 bclr 20,0` (blr).
///
/// # Arguments
/// None; both callees read the global player/manager state.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears [`E275_PLACEMENT_FLAG`]; [`da_py_demo_mng_init_course_in`] clears the manager's four
/// slot ids and two counters.
///
/// # Safety
/// The global player array and [`MANAGER_80429C94`] must be live.
///
/// # Confidence
/// high - the call order and the SDA store are literal; the flag has no other
/// meaning in the tree, hence the neutral name.
///
/// Symbol: `daPyMng_c::courseIn()`
pub unsafe fn da_py_mng_course_in() {
    da_py_mng_create_course_init();
    platform::write_u32(E275_PLACEMENT_FLAG, 0);
    da_py_demo_mng_init_course_in(platform::read_u32(MANAGER_80429C94) as usize);
}

// ===========================================================================
// Wave 276 lane E (`_E276`) - gap batch 6, player-band bodies
// ===========================================================================
//
// Two untabled gap bodies from the wave-266 candidate set, re-verified against
// `work/dol/main.elf` with the current documented extents. Selection:
// `work/wave276/e_pick.mjs`; ELF re-walk and disassembly: `e_verify.mjs`,
// `e_verify_stdout.txt` and `e_dis_rest.txt`. The first is a deleting
// destructor; the second is the "stand on ground height" setter used by
// [`da_pl_base_update_ride_nat`].

// ---------------------------------------------------------------------------
// 0x80057980 - deleting destructor of the 0x803089A0 class
// ---------------------------------------------------------------------------

/// Deleting destructor: frees the object when the signed flag is positive and
/// returns the pointer unchanged.
///
/// The same body as [`s_state_id_chk_if_dtor`] in `game::path`; the isolated data word
/// `0x803089B8` names it, one slot after the four-method `0x803089A0` table.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80057980`.
/// - Extent: `0x80057980..0x800579C0` (64 bytes, 15 instructions), ending at
///   the `blr` at `0x800579BC`; three zero words precede it at
///   `0x80057974..0x80057980` and the next body starts at `0x800579C0`.
/// - Reach: no `b` or `bl` targets it; the isolated word `0x803089B8` names it
///   (not part of a pointer run).
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `cmpi cr0,0,r3,0`;
///   `stw r0,0x14(r1)`; `stw r31,0x0C(r1)`; `mr r31,r3`;
///   `bc 12,2,+0x10` (beq to the return); `cmpi cr0,0,r4,0`;
///   `bc 4,1,+0x08` (branch when `release <= 0`);
///   `bl 0x802B9280`; `mr r3,r31`; epilogue; `4E800020 bclr 20,0` (blr).
///
/// # Arguments
/// - `this`: object pointer; may be null.
/// - `release`: signed flag; freeing happens only when `release > 0`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls [`DEALLOC_802B9280`] on the guarded path.
///
/// # Safety
/// A non-null `this` with a positive `release` must be a heap object that
/// `0x802B9280` can free.
///
/// # Confidence
/// high - the two guards, the free and the return are literal.
pub unsafe fn release_free_if_flag_80057980(this: usize, release: i32) -> usize {
    if this != 0 && release > 0 {
        platform::call1(DEALLOC_802B9280, this as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80057D30 - set the "stand" flag and the cached ground height
// ---------------------------------------------------------------------------

/// Sets event flag `0x59` and stores the supplied height at `+0x1160`.
///
/// The stored word is the cached ground height that [`da_pl_base_update_ride_nat`] copies
/// into `+0xB0` once flag `0x58` is set; setting flag `0x59` re-arms that
/// gate. `f1` is copied into the non-volatile `f31` across the
/// [`da_pl_base_on_status`] call, then written to the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80057D30`.
/// - Extent: `0x80057D30..0x80057D70` (64 bytes, 15 instructions), ending at
///   the `blr` at `0x80057D6C`; two zero words precede it at
///   `0x80057D28..0x80057D30` and the next body starts at `0x80057D70`.
/// - Reach: no `b` or `bl` in the executable segments targets it; no data word
///   names it, so its only possible entries are computed addresses.
/// - Observed: `stwu r1,-0x20(r1)`; `mflr r0`; `li r4,0x59`;
///   `stw r0,0x24(r1)`; `stfd f31,0x18(r1)`; `fmr f31,f1`;
///   `stw r31,0x14(r1)`; `mr r31,r3`; `bl 0x80056C70`;
///   `stfs f31,0x1160(r31)`; `lfd f31,0x18(r1)`; epilogue;
///   `4E800020 bclr 20,0` (blr).
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `height`: height stored at `+0x1160`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets event flag `0x59` and writes the `+0x1160` float.
///
/// # Safety
/// `player` must be live and writable through `+0x1160`; the flag id must
/// select a word inside the actor's flag array (the original does no bounds
/// check).
///
/// # Confidence
/// high - the flag id, the `fmr` copy across the call and the `stfs` are
/// literal.
///
/// Symbol: `daPlBase_c::setRideNat(float)`
pub unsafe fn da_pl_base_set_ride_nat(player: usize, height: f32) {
    da_pl_base_on_status(player, 0x59);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1160(height);
}

// ===========================================================================
// Wave 280 lane E (`_E280`) - gap batch 10, player-band bodies
// ===========================================================================
//
// Two untabled gap bodies from `work/wave266/e_candidates.tsv`, re-verified
// against `work/dol/main.elf` with the current documented extents. Selection:
// `work/wave280/e_pick.mjs`; ELF re-walk and disassembly: `e_verify.mjs` and
// `e_verify_stdout.txt`. Both start with `9421FFF0`, each recursive descent
// ends on exactly one `blr`, neither overlaps a documented extent and no data
// word names either start. Their owning modules are `game::player`: the first
// is the sibling of the `0x80052030` predicate, the second is the constructor
// that owns the container whose releaser is [`d_actor_mng_c_floor_entry_info_dtor`].

/// Reports whether event flag `0x72` is set and the state byte is exactly `1`.
///
/// The sibling [`da_pl_base_is_control_demo_wait`] returns `1` when the flag is clear or the byte
/// is non-zero; this body is the stricter, inverted test: the flag must be set
/// and `+0x3F4` must equal exactly `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80052120`.
/// - Extent: `0x80052120..0x80052170` (80 bytes, 18 instructions), ending at
///   the `blr` at `0x8005216C`; two zero words precede it at
///   `0x80052118`/`0x8005211C` and the next documented extent starts at
///   `0x80052170`.
/// - Reach: no `b` or `bl` in the executable segments targets it, and no data
///   word names it.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `38800072 li r4,0x72`;
///   `stw r0,0x14(r1)`; `stw r31,0xC(r1)`; `mr r31,r3`;
///   `48004BB9 bl 0x80056CF0`; `2C030000 cmpi cr0,0,r3,0`;
///   `41820018 bc 12,2,+0x18` (beq, to the `0` arm);
///   `881F03F4 lbz r0,0x3F4(r31)`; `2C000001 cmpi cr0,0,r0,1`;
///   `4082000C bc 4,2,+0x0C` (bne, to the `0` arm); `li r3,1`;
///   `48000008 b +0x08`; `li r3,0`; epilogue; `4E800020 bclr 20,0` (blr).
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when flag `0x72` is set and `+0x3F4 == 1`, otherwise `0`.
///
/// # Side effects
/// None; [`da_pl_base_is_status`] only reads the event-flag array.
///
/// # Safety
/// `player` must be live and the flag id must select a word inside the actor's
/// flag array.
///
/// # Confidence
/// high - the flag id, the state compare and both constant returns are literal.
///
/// Symbol: `daPlBase_c::isControlDemoWalk()`
pub unsafe fn da_pl_base_is_control_demo_walk(player: usize) -> u32 {
    if da_pl_base_is_status(player, 0x72) == 0 {
        return 0;
    }
    if crate::game::layouts::DaPlBase::at(player as usize).unk_3f4() == 1 {
        1
    } else {
        0
    }
}

/// Constructs the `0x20`-element container of the effect object and publishes
/// the object.
///
/// The container at `+0x48` is filled by
/// [`W92_TIMER_REGISTER_802DC9A0`] with the no-op element constructor
/// `0x800663D0`, the per-element releaser [`d_actor_mng_c_floor_entry_info_dtor`], element stride
/// `0x10` and `0x20` elements. The object itself is then stored in the angle
/// source word [`W92_ANGLE_SOURCE_80429D40`], which
/// [`d_actor_mng_dtor`]/`d_actor_mng_get_obj_bg_zpos` read back, and returned.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80066380`.
/// - Extent: `0x80066380..0x800663D0` (80 bytes, 19 instructions), ending at
///   the `blr` at `0x800663CC`; three zero words precede it at
///   `0x80066374..0x80066380`; the next body is the no-op element constructor
///   at `0x800663D0` and the releaser starts at `0x800663E0`
///   ([`d_actor_mng_c_floor_entry_info_dtor`]).
/// - Reach: no `b` or `bl` in the executable segments targets it, and no data
///   word names it.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `3C808006 lis r4,0x8006`;
///   `3CA08006 lis r5,0x8006`; `stw r0,0x14(r1)`;
///   `388463D0 addi r4,r4,25552` (= `0x800663D0`);
///   `38A563E0 addi r5,r5,25568` (= `0x800663E0`); `li r6,0x10`;
///   `stw r31,0xC(r1)`; `mr r31,r3`; `li r7,0x20`; `addi r3,r3,0x48`;
///   `482765F1 bl 0x802DC9A0`; `93EDA6C0 stw r31,-0x5940(r13)`;
///   `mr r3,r31`; epilogue; `4E800020 bclr 20,0` (blr).
///
/// # Arguments
/// - `this`: effect object whose `+0x48` container is constructed; returned
///   unchanged.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Constructs up to `0x20` elements and publishes `this` in
/// [`W92_ANGLE_SOURCE_80429D40`].
///
/// # Safety
/// `this + 0x48` must be writable for `0x20 * 0x10` bytes and the container
/// helper's callbacks must be safe to call.
///
/// # Confidence
/// high - both callback addresses, the stride, the count and the SDA store are
/// literal; the releaser is the already-translated [`d_actor_mng_c_floor_entry_info_dtor`].
pub unsafe fn init_element_container_publish_80066380(this: usize) -> usize {
    platform::call5(
        W92_TIMER_REGISTER_802DC9A0,
        (this + 0x48) as u32,
        0x8006_63D0,
        0x8006_63E0,
        0x10,
        0x20,
    );
    platform::write_u32(W92_ANGLE_SOURCE_80429D40, this as u32);
    this
}

// ===========================================================================
// Wave 281 lane E (`_E281`) - gap batch 11, player-band bodies
// ===========================================================================
//
// Three untabled gap bodies from `work/wave266/e_candidates.tsv`, re-verified
// against `work/dol/main.elf`. Selection: `work/wave281/e_pick.mjs`; ELF
// re-walk: `work/wave281/e_verify.mjs` / `e_verify_stdout.txt`. All three start
// with `9421FFF0`, each descent ends on exactly one `blr`, none overlaps a
// documented extent and none is a pointer-run interior.

/// Runs the actor's `+0x3A4` slot when the movement query reports active.
///
/// The player's scene sub-object is `+0xDE8` and the query lives at its
/// `+0x04` word plus `0x28`, exactly the pair [`da_pl_base_hip_action_stand_normal`] tests. When
/// `0x80169020(inner + 0x28)` answers non-zero the body calls virtual slot
/// `+0x3A4` on the player and returns; a zero answer returns immediately. Slot
/// `+0x3A4` is the landing/hit slot already called by [`da_pl_base_set_hip_attack_kinopio_start`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800491F0`.
/// - Extent: `0x800491F0..0x80049244` (84 bytes, 20 instructions), ending at
///   the `blr` at `0x80049240`; one zero word precedes it at `0x800491EC`
///   (after [`da_pl_base_set_hip_attack_to_stoop`]'s `blr`), three zero words follow, and the next
///   function `0x80049250` - the second handler of the same record table -
///   starts at `0x80049250`.
/// - Reach: no `b` or `bl` in the executable segments targets it. One data
///   word names it: `0x80307C5C`, the handler field of the 12-byte record
///   `{0,-1,0x800491F0}` at `0x80307C54`, whose neighbouring record at
///   `0x80307C60` names `0x80049250`. The other two words of each record are
///   `0`/`-1`, so the handler words do not form a run of three consecutive
///   exec-pointing pointers.
/// - Table: `0x80307C54` (records `{0,-1,0x800491F0}`, `{0,-1,0x80049250}`,
///   next to the `"Wm_mr_drop"` name at `0x80307C40`).
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `stw r31,0xC(r1)`; `mr r31,r3`; `lwz r4,0xDE8(r3)`; `lwz r3,4(r4)`;
///   `addi r3,r3,0x28`; `bl 0x80169020`; `cmpi cr0,0,r3,0`;
///   `41820018 bc 12,2` (`beq`, to the epilogue); `lwz r12,0x60(r31)`;
///   `mr r3,r31`; `lwz r12,0x3A4(r12)`; `mtctr r12`;
///   `4E800421 bcctrl 20,0l` (virtual call, falls through); epilogue;
///   `4E800020 bclr 20,0` (blr).
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// At most one virtual `+0x3A4` call.
///
/// # Safety
/// `player + 0xDE8` must point at the scene sub-object and the vtable at
/// `player + 0x60` must be live.
///
/// # Confidence
/// medium - the query, the polarity and the slot are literal; the "attack pose
/// branch" reading is `// inferred:` from the surrounding pose bodies.
///
/// Symbol: `daPlBase_c::HipAction_Ready()`
pub unsafe fn da_pl_base_hip_action_ready(player: usize) {
    let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
    let inner = DPyMdlMng::at(sub).model() as usize;
    if platform::call1(0x8016_9020, (inner + 0x28) as u32) == 0 {
        return;
    }
    let _ = call_actor_slot1(player, 0x3A4);
}

/// Clears the post-character-change latch and three event flags.
///
/// The two words at `+0x1074`/`+0x1078` are zeroed first (the pose field
/// [`da_pl_base_init_demo_in_dokan`] sets to `0` or `0x23`, and its neighbour), then event flags
/// `0xC1`, `0x2A` and `0x5E` are cleared through [`da_pl_base_off_status`]. The literal
/// `0xC1` is loaded before the two stores, so the first flag clear reuses it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8004EA20`.
/// - Extent: `0x8004EA20..0x8004EA74` (84 bytes, 20 instructions), ending at
///   the `blr` at `0x8004EA70`; one zero word precedes it at `0x8004EA1C`
///   (after `0x8004EA18`'s `blr`) and three zero words follow before the next
///   prologue at `0x8004EA80`.
/// - Reach: four `b` instructions target it, all at `0x8004F110`, `0x8004F140`,
///   `0x8004F170` and `0x8004F1A0` (the tail arms of the character-change
///   dispatch); no `bl` targets it and no data word names it.
/// - Table: none.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `li r4,0xC1`; `stw r0,0x14(r1)`;
///   `li r0,0`; `stw r31,0xC(r1)`; `mr r31,r3`; `stw r0,0x1074(r3)`;
///   `stw r0,0x1078(r3)`; `bl 0x80056CB0`; `mr r3,r31`; `li r4,0x2A`;
///   `bl 0x80056CB0`; `mr r3,r31`; `li r4,0x5E`; `bl 0x80056CB0`; epilogue;
///   `4E800020 bclr 20,0` (blr).
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two word stores and three event-flag clears.
///
/// # Safety
/// `player + 0x1074`/`+0x1078` must be writable and the flag ids must select
/// words inside the actor's `+0x1014` flag array.
///
/// # Confidence
/// high - every instruction is a literal store, load or flag clear.
///
/// Symbol: `daPlBase_c::endDemoInDokan()`
pub unsafe fn da_pl_base_end_demo_in_dokan(player: usize) {
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1074(0);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1078(0);
    da_pl_base_off_status(player, 0xC1);
    da_pl_base_off_status(player, 0x2A);
    da_pl_base_off_status(player, 0x5E);
}

/// Places the object relative to the actor whose id it stores at `+0x3D0`.
///
/// The word at `+0x3D0` is resolved with the actor-id lookup
/// [`W88_RESOLVE_80162D00`] (`0x80162D00`). When the lookup finds an actor the
/// object is repositioned through [`da_light_base_rotation_move`] and the anchor pointer is
/// returned; a missing actor is returned as `0` and nothing is written. The
/// return value is the lookup result in both cases.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800618F0`.
/// - Extent: `0x800618F0..0x80061944` (84 bytes, 20 instructions), ending at
///   the `blr` at `0x80061940`; one zero word precedes it at `0x800618EC`
///   (after `0x800618E8`'s `blr`) and three zero words follow before the next
///   prologue at `0x80061950`.
/// - Reach: no `b` or `bl` in the executable segments targets it, and no data
///   word names it.
/// - Table: none.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `stw r31,0xC(r1)`; `stw r30,0x8(r1)`; `mr r30,r3`; `lwz r3,0x3D0(r3)`;
///   `bl 0x80162D00`; `cmpi cr0,0,r3,0`; `mr r31,r3`;
///   `41820010 bc 12,2` (`beq`, to the return); `mr r3,r30`;
///   `mr r4,r31`; `bl 0x800616A0`; `mr r3,r31`; epilogue;
///   `4E800020 bclr 20,0` (blr).
///
/// # Arguments
/// - `this`: object holding the anchor id at `+0x3D0`.
///
/// # Returns
/// The resolved anchor actor, or `0` when the id does not resolve.
///
/// # Side effects
/// May write `this.x/y/z` (and `+0x3E0` in modes `2`/`3`) through
/// [`da_light_base_rotation_move`].
///
/// # Safety
/// `this` must be readable at `+0x3D0` and writable through `+0x3DC`; the
/// anchor lookup must be safe to call.
///
/// # Confidence
/// high - the lookup, the branch and the returned register are literal.
pub unsafe fn place_relative_to_resolved_actor_800618f0(this: usize) -> usize {
    let anchor = platform::call1(W88_RESOLVE_80162D00, PlUnk800618f0::at(this).unk_3d0()) as usize;
    if anchor != 0 {
        da_light_base_rotation_move(this, anchor);
    }
    anchor
}

// ===========================================================================
// Wave 282 lane E (`_E282`) - the last two class scans and the +0x54 tick walk
// ===========================================================================
//
// [`da_light_base_search_parent`] dispatches its selector to four class scans, all four of
// which are now translated here and called directly: `0x800613C0`
// (class `0x1E9`, low tag nibble `(word >> 4) & 0xF`), `0x80061420`
// (class `0x1C0`, high tag byte `word >> 0x18`), `0x80061480` (class `0x1A3`,
// tag byte `+0x39C`) and `0x800614E0` (class `0x1A4`, tag byte `+0x3E2`). The
// fifth body, `0x8006CB40`, is the `+0x54` sibling of [`d_base_actor_draw2_d_actor_on_lyt1`] (which
// calls slot `+0x50`) in the same type-`2` registry walk.

/// Returns the first live class-`0x1E9` object whose packed tag nibble equals
/// `selector`.
///
/// The walk passes the previous object back to `0x80162D50` as its start node,
/// so the whole chain is visited once, in registry order. The comparison is
/// unsigned (`cmpl`); the tag is the `(word >> 4) & 0xF` nibble of the object's
/// `+0x4` word (`rlwinm r0,r0,28,28,31`).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800613C0`.
/// - Extent: `0x800613C0..0x8006141C` (92 bytes, 23 words), ending at the `blr`
///   at `0x80061418`; two zero words fill `0x8006141C..0x80061420` and the
///   `0x1C0` sibling [`find_obj_1c0_by_tag_byte_80061420`] follows.
/// - Reach: the only reference is `4BFFFE58 b 0x800613C0` at `0x80061568`, the
///   selector-`0` arm of [`da_light_base_search_parent`]; no data word holds its address and no
///   REL ELF branches to it.
/// - Table: none.
/// - Observed: `9421FFF0 stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `stw r31,0xC(r1)`; `mr r31,r3`; `li r3,0`; `b 0x800613F0`; body
///   `80030004 lwz r0,0x4(r3)` / `5400E73E rlwinm r0,r0,28,28,31` /
///   `7C1F0040 cmpl cr0,r31,r0` / `40820008 bc 4,2` (`bne`, back to the head);
///   `b 0x80061408` (epilogue, leaving the object in `r3`); head `mr r4,r3` /
///   `li r3,0x1E9` / `bl 0x80162D50`; `cmpi cr0,0,r3,0` /
///   `4082FFDC bc 4,2` (`bne`, back to the body); `li r3,0`; epilogue;
///   `4E800020 blr`.
/// - Evidence: `work/wave283/e_dis.txt`.
///
/// # Arguments
/// - `selector`: value compared against the object's tag nibble (`r3`).
///
/// # Returns
/// The matching object, or `0` when the class chain is exhausted.
///
/// # Side effects
/// None beyond the registry walk.
///
/// # Safety
/// The `0x80377A10` registry list and every returned node's `+0x4` word must be
/// readable.
///
/// # Confidence
/// high - the lookup, the unsigned compare, the `rlwinm` nibble extraction and
/// the two exits are literal; the rewrite as a `loop` keeps the original
/// "test the current node, then fetch the next" order.
pub unsafe fn find_obj_1e9_by_tag_nibble_800613c0(selector: u32) -> usize {
    let mut previous = 0u32;
    loop {
        if previous != 0
            && ((FBase::at(previous as usize).params() >> 4) & 0xF) == selector
        {
            return previous as usize;
        }
        previous = crate::resource::registry::f_manager_search_base_by_prof_name(0x1E9, previous);
        if previous == 0 {
            return 0;
        }
    }
}

/// Returns the first live class-`0x1C0` object whose high tag byte equals
/// `selector`.
///
/// Exact mirror of [`find_obj_1e9_by_tag_nibble_800613c0`] with the class word `0x1C0` and the tag byte
/// `(word >> 0x18) & 0xFF` of the object's `+0x4` word (`rlwinm r0,r0,8,24,31`).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80061420`.
/// - Extent: `0x80061420..0x8006147C` (92 bytes, 23 words), ending at the `blr`
///   at `0x80061478`; two zero words fill `0x8006147C..0x80061480` and the
///   class-`0x1A3` scan [`find_obj_1a3_by_tag_byte_80061480`] follows.
/// - Reach: the only reference is `4BFFFEB0 b 0x80061420` at `0x80061570`, the
///   selector-`1` arm of [`da_light_base_search_parent`]; no data word holds its address and no
///   REL ELF branches to it.
/// - Table: none.
/// - Observed: identical to [`find_obj_1e9_by_tag_nibble_800613c0`] with `li r3,0x1C0` and
///   `5400463E rlwinm r0,r0,8,24,31`; the loop edge is the same
///   `4082FFDC bc 4,2` at `0x80061460`.
/// - Evidence: `work/wave283/e_dis.txt`.
///
/// # Arguments
/// - `selector`: value compared against the object's tag byte (`r3`).
///
/// # Returns
/// The matching object, or `0` when the class chain is exhausted.
///
/// # Side effects
/// None beyond the registry walk.
///
/// # Safety
/// The `0x80377A10` registry list and every returned node's `+0x4` word must be
/// readable.
///
/// # Confidence
/// high - mirror of [`find_obj_1e9_by_tag_nibble_800613c0`]; every instruction except the two literals
/// is identical.
pub unsafe fn find_obj_1c0_by_tag_byte_80061420(selector: u32) -> usize {
    let mut previous = 0u32;
    loop {
        if previous != 0
            && ((FBase::at(previous as usize).params() >> 0x18) & 0xFF) == selector
        {
            return previous as usize;
        }
        previous = crate::resource::registry::f_manager_search_base_by_prof_name(0x1C0, previous);
        if previous == 0 {
            return 0;
        }
    }
}

/// Returns the first live class-`0x1A3` object whose tag byte `+0x39C`
/// equals `selector`.
///
/// The walk passes the previous object back to `0x80162D50` as its start node,
/// so the whole chain is visited once, in registry order. The comparison is
/// unsigned (`cmpl`), and the tag byte is zero-extended by `lbz`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export for `0x80061480`.
/// - Extent: `0x80061480..0x800614D8` (88 bytes, 19 executed instructions),
///   ending at the `blr` at `0x800614D4`; two zero words fill
///   `0x800614D8..0x800614E0` and the `0x1A4` sibling [`find_obj_1a4_by_tag_byte_800614e0`] follows.
/// - Reach: the only reference is `4BFFFF08 b 0x80061480` at `0x80061578`, the
///   selector-`2` arm of [`da_light_base_search_parent`]; no data word holds its address.
/// - Table: none.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `stw r31,0xC(r1)`; `mr r31,r3`; `li r3,0`; `b 0x800614AC`; body
///   `8803039C lbz r0,0x39C(r3)`; `7C1F0040 cmpl cr0,r31,r0`;
///   `40820008 bc 4,2` (`bne`, back to the head); `b 0x800614C4` (epilogue,
///   leaving the object in `r3`); head `mr r4,r3`; `li r3,0x1A3`;
///   `bl 0x80162D50`; `cmpi cr0,0,r3,0`; `4082FFE0 bc 4,2` (`bne`, back to
///   the body); `li r3,0`; epilogue; `4E800020 bclr 20,0` (`blr`).
///
/// # Arguments
/// - `selector`: value compared against the object's `+0x39C` byte (`r3`).
///
/// # Returns
/// The matching object, or `0` when the class chain is exhausted.
///
/// # Side effects
/// None beyond the registry walk.
///
/// # Safety
/// The `0x80377A10` registry list and every returned node's `+0x39C` byte must
/// be readable.
///
/// # Confidence
/// high - the lookup, the unsigned compare, the tag offset and the two exits
/// are literal; the class/tag roles match [`da_light_base_search_parent`]'s documented
/// selector `2`.
pub unsafe fn find_obj_1a3_by_tag_byte_80061480(selector: u32) -> usize {
    let mut previous = 0u32;
    loop {
        let object = crate::resource::registry::f_manager_search_base_by_prof_name(0x1A3, previous);
        if object == 0 {
            return 0;
        }
        if PlUnk1a3::at(object as usize).unk_39c() as u32 == selector {
            return object as usize;
        }
        previous = object;
    }
}

/// Returns the first live class-`0x1A4` object whose tag byte `+0x3E2`
/// equals `selector`.
///
/// Exact mirror of [`find_obj_1a3_by_tag_byte_80061480`] with the class word `0x1A4` and the tag
/// offset `+0x3E2`, i.e. selector `3` of [`da_light_base_search_parent`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export for `0x800614E0`.
/// - Extent: `0x800614E0..0x80061538` (88 bytes, 19 executed instructions),
///   ending at the `blr` at `0x80061534`; two zero words fill
///   `0x80061538..0x80061540` and the tabled dispatcher `0x80061540` follows.
/// - Reach: the only reference is `4BFFFF60 b 0x800614E0` at `0x80061580`, the
///   selector-`3` arm of [`da_light_base_search_parent`]; no data word holds its address.
/// - Table: none.
/// - Observed: identical to [`find_obj_1a3_by_tag_byte_80061480`] with `li r3,0x1A4` and
///   `880303E2 lbz r0,0x3E2(r3)`; the loop edges are the same
///   `4082FFE0 bc 4,2` at `0x8006151C`.
///
/// # Arguments
/// - `selector`: value compared against the object's `+0x3E2` byte (`r3`).
///
/// # Returns
/// The matching object, or `0` when the class chain is exhausted.
///
/// # Side effects
/// None beyond the registry walk.
///
/// # Safety
/// The `0x80377A10` registry list and every returned node's `+0x3E2` byte must
/// be readable.
///
/// # Confidence
/// high - mirror of [`find_obj_1a3_by_tag_byte_80061480`]; every instruction except the two literals
/// is identical.
pub unsafe fn find_obj_1a4_by_tag_byte_800614e0(selector: u32) -> usize {
    let mut previous = 0u32;
    loop {
        let object = crate::resource::registry::f_manager_search_base_by_prof_name(0x1A4, previous);
        if object == 0 {
            return 0;
        }
        if PlUnk1a4::at(object as usize).unk_3e2() as u32 == selector {
            return object as usize;
        }
        previous = object;
    }
}

/// Calls vtable slot `+0x54` on every type-`2` node of the registry.
///
/// The cursor is stored from the lookup result *before* the zero test, exactly
/// as in [`d_base_actor_draw2_d_actor_on_lyt1`]; only the slot differs (`0x54` here, `0x50` there).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export for `0x8006CB40`.
/// - Extent: `0x8006CB40..0x8006CB98` (88 bytes, 20 executed instructions),
///   ending at the `blr` at `0x8006CB94`; two zero words fill
///   `0x8006CB98..0x8006CBA0` and the tabled bank constructor `0x8006CBA0`
///   follows.
/// - Reach: no `b`, `bl` or `bc` in the executable segments names it and no
///   data word holds its address.
/// - Table: none.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `stw r31,0xC(r1)`; `li r31,0`; `b 0x8006CB6C`; body
///   `819F0060 lwz r12,0x60(r31)`; `mr r3,r31`; `818C0054 lwz r12,0x54(r12)`;
///   `7D8903A6 mtspr 0x9,r12`; `4E800421 bcctrl 20,0l` (virtual call, falls
///   through); head `mr r4,r31`; `li r3,2`; `bl 0x80162DB0`;
///   `cmpi cr0,0,r3,0`; `mr r31,r3`; `4082FFD8 bc 4,2` (`bne`, back to the
///   body); epilogue; `4E800020 bclr 20,0` (`blr`).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x80162DB0(2, cursor)` lookup per iteration and one indirect call per
/// node.
///
/// # Safety
/// Every returned node must have a readable `+0x60` vtable with a callable
/// `+0x54` entry, and the registry must not be mutated during the walk.
///
/// # Confidence
/// high - the loop, the cursor update order and the two-step vtable load are
/// literal; the target address is already translated as
/// `crate::resource::registry::f_manager_search_base_by_group_type`.
///
/// Symbol: `dBaseActor_c::draw2DActorOnLyt2()`
pub unsafe fn d_base_actor_draw2_d_actor_on_lyt2() {
    let mut cursor = 0u32;
    loop {
        let object = crate::resource::registry::f_manager_search_base_by_group_type(2, cursor);
        cursor = object;
        if object == 0 {
            break;
        }
        let vtable = platform::read_u32(object as usize + crate::game::layouts::DAcPy::OFFSET_VPTR) as usize;
        let method = ActUnkDBaseActorDraw2DActorOnLyt2VtableView::at(vtable).unk_54() as usize;
        platform::call1(method, object);
    }
}

// ===========================================================================
// Wave 282 lane D (`_D282`) - the `0x80307910` actor-family base vtable
// ===========================================================================
//
// **Shape.** `0x80307910` is a virtual-method table, not a state table or a
// plain array. It is made of a two-word RTTI header `{0, 0}` at
// `0x80307910`/`0x80307914`, a null slot 0 at `0x80307918` (the base class
// declares the slot but emits no body), and 71 implemented method words
// `0x8030791C..0x80307A34`. That 71-word run is the "array" the wave-282
// census names after `0x80307914`; the whole block spans
// `0x80307910..0x80307A38` (296 bytes).
//
// | item | value |
// |---|---|
// | vtable pointer / header | `0x80307910` = `{0, 0}` |
// | slot 0 | `0x80307918` = `0` (null / pure) |
// | 71 method slots | `0x8030791C..0x80307A34` (284 bytes) |
// | following word | `0x80307A38` = `0x6733642F` = `"g3d/"` |
//
// **Install site.** Only two sites in the image write `0x80307910`: the two
// `d_basesNP` derived constructors, each storing it at `object + 0x60` before
// building the `+0x3DC` member and then overwriting it with the derived class
// table:
//
// ```text
// ; 0x806C9080 - allocate 0x4F0 and construct
// 0x806C90A8: lis  r4,0x8030
// 0x806C90B0: addi r4,r4,0x7910     ; 0x80307910
// 0x806C90B4: stw  r4,r31+0x60      ; base vtable during member construction
// 0x806C90B8: bl   0x8007F7A0       ; build the +0x3DC member
// 0x806C90C8: stw  r4,r31+0x60      ; 0x807F9700, the derived vtable
//
// ; 0x80717AE0 - allocate 0x4A10 and construct
// 0x80717B0C: lis  r4,0x8030
// 0x80717B14: addi r4,r4,0x7910     ; 0x80307910
// 0x80717B18: stw  r4,r31+0x60
// 0x80717B1C: bl   0x8007F7A0
// 0x80717B2C: stw  r3,r31+0x60      ; 0x80807DC0, the derived vtable
// ```
//
// The derived tables keep the same slot grid but override 11 slots each:
// `0, 6, 9, 16, 20, 21, 24, 25, 27, 29, 44` (slot 0 is the base's pure slot;
// slots 20/21/24/25/27/29/44 are the same seven `d_basesNP` thunks in both
// derived tables). The other 61 slots below are shared unchanged.
// The `0x807F9700` class carries the string `"lift_zen_yogan_down"`; the
// `0x80807DC0` class is its sibling.
//
// **Containment.** The block sits in the second `main.dol` data section
// (`0x802FE3A0..0x80351640`). Immediately before it is the `daNetEnemy_c`
// static-data unit: its two `StateID` strings at `0x80307868`/`0x80307888`,
// its parameter blocks at `0x80307820`/`0x80307844`, its descriptor vtables
// `0x803078A8`/`0x803078DC`, and its own actor vtable `0x80307580` (slots
// `0x80307588..0x8030781C`). Immediately after it the `obj_dokan` unit starts
// with `"g3d/obj_dokan.brres"` at `0x80307A38`.
//
// **Identity.** `// inferred:` the table is the `main.dol` base-class vtable of
// the `daNetEnemy_c` actor family. `daNetEnemy_c`'s own table `0x80307580`
// keeps 36 of the 71 slots and replaces 35 with net-enemy bodies, while the
// `daLiftDownOnBase_c` table `0x80307068` keeps the whole slot 1..53 run and
// the same 18-word tail. That tail (slots 54..71, the `0x80042C70` block
// below) is the lift-state virtual set: each body tail-calls the `+0x394`
// state machine with one of the `daLiftDownOnBase_c` descriptors published by
// [`crate::boot::init_tables::install_six_states_80042f20`] (`0x8035400C` Wait, `0x8035404C`
// Go, `0x8035408C` Return, `0x8035410C` MoveForever). The `daNetEnemy_c` and
// `obj_dokan` strings around the block are data-unit neighbours, not the
// class; `obj_dokan`'s own table is the next one at `0x80307A70`.
//
// **Census.** 71 slots: 50 already had a body, 21 were open. Five of the 21
// are prologue bodies (`0x80045450`, `0x80045490`, `0x80045520`, `0x80042CE0`,
// `0x80042D60`); the other 16 are non-prologue entries (13 one-word `blr`
// stubs, two 40-byte state-change forwarders and one 4-byte tail branch).
// This pass translates all 21, so the table re-scans as 71/71.
//
// Slot numbers below are vtable slots; slot `n` is array word `n - 1` at
// `0x8030791C + 4 * (n - 1)`. All addresses are main-DOL virtual addresses.

/// `0x8007F950` - unlink/stop the `+0x3DC` track object (already used by
/// [`da_obj_spin_child_base_do_delete`] as the `+0x3E0` member's update).
pub(crate) const D282_FN_8007F950: usize = 0x8007_F950;
/// `0x8007FDA0` - step the `+0x3DC` kinematic track once (reads the owner at
/// `+0x00`, recomputes the rotated corner block and copies the owner position).
pub(crate) const D282_FN_8007FDA0: usize = 0x8007_FDA0;
/// `0x8007F810` - scalar deleting destructor of the `+0x3DC` member; the
/// second argument is the free flag (`-1` keeps the block).
pub(crate) const D282_FN_8007F810: usize = 0x8007_F810;
/// `0x800671B0` - reset the actor's `+0x3A8`/`+0x3AC` interface owner and
/// optionally free the object (already translated as [`d_actor_state_dtor`]).
pub(crate) const D282_FN_800671B0: usize = 0x8006_71B0;
/// `0x80162920` - operator delete for an actor allocated by `0x801628C0`.
pub(crate) const D282_FN_80162920: usize = 0x8016_2920;
/// `0x8035400C` - `daLiftDownOnBase_c::StateID_Wait` descriptor.
pub(crate) const D282_STATE_WAIT: usize = 0x8035_400C;
/// `0x8035404C` - `daLiftDownOnBase_c::StateID_Go` descriptor.
pub(crate) const D282_STATE_GO: usize = 0x8035_404C;
/// `0x8035408C` - `daLiftDownOnBase_c::StateID_Return` descriptor.
pub(crate) const D282_STATE_RETURN: usize = 0x8035_408C;
/// `0x8035410C` - `daLiftDownOnBase_c::StateID_MoveForever` descriptor.
pub(crate) const D282_STATE_MOVE_FOREVER: usize = 0x8035_410C;

/// `+0x394` - embedded `dEn` state-machine object; its vtable `+0x18` slot is
/// the "change state" entry.
pub(crate) const D282_STATE_MACHINE: usize = 0x394;
/// `+0x3D0` - first `f32` movement target (horizontal axis).
pub(crate) const D282_TARGET_X: usize = 0x3D0;
/// `+0x3D4` - second `f32` movement target (vertical axis).
pub(crate) const D282_TARGET_Y: usize = 0x3D4;
/// `+0x3D9` - pending state byte the state machine compares against.
pub(crate) const D282_STATE_NEXT: usize = 0x3D9;
/// `+0x3DA` - current state byte.
pub(crate) const D282_STATE_CURRENT: usize = 0x3DA;
/// `+0x3DC` - second embedded object (the kinematic track/member).
pub(crate) const D282_TRACK: usize = 0x3DC;

/// `0x8042B7A0` (`r2 - 0x78E0`) - the per-step movement clamp, `0.25f`.
pub(crate) const D282_STEP_0_25: f32 = 0.25;

/// Tail-calls the state machine's `+0x18` slot with one state descriptor.
///
/// # Safety
/// `this + 0x394` must hold a readable vtable whose `+0x18` entry accepts
/// `(state machine, descriptor)`.
#[inline]
pub(crate) unsafe fn d282_change_state(this: usize, state: usize) {
    let machine = this + D282_STATE_MACHINE;
    let vtable = platform::read_u32(machine) as usize;
    let method = ActUnkD282ChangeStateVtableView::at(vtable).unk_18() as usize;
    platform::call2(method, machine as u32, state as u32);
}

/// Moves one `f32` toward `target` by at most `0.25`, returning the helper's
/// arrival flag.
///
/// `0x8015F470` is the same mover [`call_move_f32`] wraps; this variant keeps
/// the `u32` result because `0x80042D60` tests both returns.
///
/// # Safety
/// `value` must point to a writable `f32`.
#[inline]
pub(crate) unsafe fn d282_move_toward(value: usize, target: f32) -> u32 {
    let call = crate::platform::guest_fn!(0x8015_F470usize, fn(u32, f32, f32) -> u32);
    call(value as u32, target, D282_STEP_0_25)
}

// ---------------------------------------------------------------------------
// slot 3 - 0x80045490: stop the +0x3DC track
// ---------------------------------------------------------------------------

/// Stops the `+0x3DC` track object and reports success.
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row for `0x80045490`.
/// - Extent: `0x80045490..0x800454B8` (40 bytes, 10 instructions), ending at
///   the `bclr 20,0` that is the last word before the padding up to
///   `0x800454C0`.
/// - Table: slot 3 of the `0x80307910` vtable (array word 2, `0x80307924`).
///
/// # Arguments
/// - `this`: actor; `+0x3DC` is the embedded track object.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// `0x8007F950(this + 0x3DC)`; whatever the helper unlinks or clears.
///
/// # Safety
/// `this` must be a live actor whose `+0x3DC` object is accepted by the helper.
///
/// # Confidence
/// high - the single call, its argument and the constant return are literal;
/// the same callee is already used by [`da_obj_spin_child_base_do_delete`].
pub unsafe fn forward_to_d_bg_ctr_release_80045490(this: usize) -> u32 {
    platform::call1(D282_FN_8007F950, (this + D282_TRACK) as u32);
    1
}

// ---------------------------------------------------------------------------
// slot 6 - 0x80045450: step the track, then clear the state byte
// ---------------------------------------------------------------------------

/// Steps the `+0x3DC` track once, clears the current state byte and reports
/// success.
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row for `0x80045450`.
/// - Extent: `0x80045450..0x8004548C` (60 bytes, 15 instructions).
/// - Table: slot 6 of the `0x80307910` vtable (array word 5, `0x80307930`).
/// - Prologue: `stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `stw r31,0xC(r1)`.
///
/// # Arguments
/// - `this`: actor; `+0x3DC` is the track, `+0x3DA` the current state byte.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// One `0x8007FDA0(this + 0x3DC)` track step and `0x00` stored at `+0x3DA`.
///
/// # Safety
/// `this` must be live through `+0x3DC` and the track's owner word at `+0x00`
/// must be valid.
///
/// # Confidence
/// high - the step call, the byte store and the constant return are literal.
pub unsafe fn calc_bg_ctr_and_clear_3da_80045450(this: usize) -> u32 {
    platform::call1(D282_FN_8007FDA0, (this + D282_TRACK) as u32);
    PlUnk80307930::at(this).set_unk_3da(0);
    1
}

// ---------------------------------------------------------------------------
// slot 16 - 0x80045520: deleting destructor
// ---------------------------------------------------------------------------

/// Scalar deleting destructor: releases the `+0x3DC` member, runs the base
/// reset and optionally frees the actor.
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row for `0x80045520`.
/// - Extent: `0x80045520..0x80045590` (112 bytes, 28 instructions); the next
///   body starts on the following word.
/// - Table: slot 16 of the `0x80307910` vtable (array word 15, `0x80307958`).
/// - Prologue: `stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `stw r31,0xC(r1)`; `stw r30,0x8(r1)`.
///
/// # Arguments
/// - `this`: actor to release; `0` returns immediately.
/// - `free`: `> 0` asks `0x80162920` to delete the block.
///
/// # Returns
/// `this`, so a `delete` expression can chain the result.
///
/// # Side effects
/// `0x8007F810(this + 0x3DC, -1)`, then `0x800671B0(this, 0)` and, when
/// `free > 0`, `0x80162920(this)`.
///
/// # Safety
/// `this` must be a live actor of this family or `0`. The `+0x3DC` member must
/// be a valid object for `0x8007F810`.
///
/// # Confidence
/// high - every guard, the `-1` keep flag, both calls and the conditional free
/// are literal; the second `this == 0` test is redundant in the shipped code
/// and is folded into the outer guard.
pub unsafe fn destruct_bg_ctr_and_free_actor_80045520(this: usize, free: i32) -> usize {
    if this != 0 {
        platform::call2(D282_FN_8007F810, (this + D282_TRACK) as u32, u32::MAX);
        platform::call2(D282_FN_800671B0, this as u32, 0);
        if free > 0 {
            platform::call1(D282_FN_80162920, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// slot 54 - 0x80042C70: empty virtual
// ---------------------------------------------------------------------------

/// Empty virtual slot 54 - `blr`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042C70`.
/// - Extent: `0x80042C70..0x80042C74` (4 bytes); the twelve padding bytes up
///   to `0x80042C80` are outside the body.
/// - Table: slot 54 of the `0x80307910` vtable (array word 53, `0x803079F0`).
///
/// # Confidence
/// high - the only word is `0x4E800020`.
pub unsafe fn noop_80042c70() {}

// ---------------------------------------------------------------------------
// slot 55 - 0x80042C90: change to Go when the current state caught up
// ---------------------------------------------------------------------------

/// Changes to `StateID_Go` unless the current state byte already exceeds the
/// pending one.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042C90`.
/// - Extent: `0x80042C90..0x80042CB8` (40 bytes, 10 instructions); the body
///   ends on the `bcctr` tail call. The `blr` word at `0x80042CB8` belongs to
///   a separate stub that the table does not reference.
/// - Table: slot 55 of the `0x80307910` vtable (array word 54, `0x803079F4`).
/// - Shape: `lbz +0x3DA`, `lbz +0x3D9`, `cmpl`, `bclr 4,1` (return when
///   `current > next`), then `lwzu r12,+0x394`, `lwz r12,0x18(r12)`,
///   `mtctr`, `bcctr` with `r4 = 0x8035404C`.
///
/// # Arguments
/// - `this`: actor; `+0x394` state machine, `+0x3D9`/`+0x3DA` state bytes.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One state-machine `+0x18` call when the guard passes.
///
/// # Safety
/// `this` must be a live actor with a readable state machine at `+0x394`.
///
/// # Confidence
/// high - the compare, the guard direction, the two offsets and the state
/// descriptor are literal.
pub unsafe fn change_state_go_unless_3da_above_3d9_80042c90(this: usize) {
    if PlUnk80307930::at(this).unk_3da() > PlUnk80307930::at(this).unk_3d9() {
        return;
    }
    d282_change_state(this, D282_STATE_GO);
}

// ---------------------------------------------------------------------------
// slot 56 - 0x80042C80: empty virtual
// ---------------------------------------------------------------------------

/// Empty virtual slot 56 - `blr`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042C80`.
/// - Extent: `0x80042C80..0x80042C84` (4 bytes); twelve padding bytes follow.
/// - Table: slot 56 of the `0x80307910` vtable (array word 55, `0x803079F8`).
///
/// # Confidence
/// high - the only word is `0x4E800020`.
pub unsafe fn noop_80042c80() {}

// ---------------------------------------------------------------------------
// slot 57 - 0x80042CC0: empty virtual
// ---------------------------------------------------------------------------

/// Empty virtual slot 57 - `blr`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042CC0`.
/// - Extent: `0x80042CC0..0x80042CC4` (4 bytes); twelve padding bytes follow.
/// - Table: slot 57 of the `0x80307910` vtable (array word 56, `0x803079FC`).
///
/// # Confidence
/// high - the only word is `0x4E800020`.
pub unsafe fn noop_80042cc0() {}

// ---------------------------------------------------------------------------
// slot 58 - 0x80042CE0: integrate, then change to Return
// ---------------------------------------------------------------------------

/// Integrates the velocity into the position, then changes to
/// `StateID_Return` unless the current state already overshoots.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042CE0`.
/// - Extent: `0x80042CE0..0x80042D38` (88 bytes, 22 instructions), ending on
///   the `bclr`; two zero padding words follow up to `0x80042D40`.
/// - Table: slot 58 of the `0x80307910` vtable (array word 57, `0x80307A00`).
/// - Prologue: `stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `stw r31,0xC(r1)`.
///
/// # Arguments
/// - `this`: actor; `+0xE8` velocity is advanced into `+0xAC..+0xB4` by
///   [`d_base_actor_pos_move_8006cd40`], then `+0x3D9`/`+0x3DA` gate the state change.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three position stores inside [`d_base_actor_pos_move_8006cd40`] and at most one state-machine
/// `+0x18` call.
///
/// # Safety
/// `this` must be live through `+0x3DC` and the state machine at `+0x394`.
///
/// # Confidence
/// high - the call, the compare and the descriptor `0x8035408C` are literal.
pub unsafe fn integrate_velocity_then_return_state_80042ce0(this: usize) {
    d_base_actor_pos_move_8006cd40(this);
    if PlUnk80307930::at(this).unk_3da() <= PlUnk80307930::at(this).unk_3d9() {
        d282_change_state(this, D282_STATE_RETURN);
    }
}

// ---------------------------------------------------------------------------
// slot 59 - 0x80042CD0: empty virtual
// ---------------------------------------------------------------------------

/// Empty virtual slot 59 - `blr`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042CD0`.
/// - Extent: `0x80042CD0..0x80042CD4` (4 bytes); twelve padding bytes follow.
/// - Table: slot 59 of the `0x80307910` vtable (array word 58, `0x80307A04`).
///
/// # Confidence
/// high - the only word is `0x4E800020`.
pub unsafe fn noop_80042cd0() {}

// ---------------------------------------------------------------------------
// slot 60 - 0x80042D40: empty virtual
// ---------------------------------------------------------------------------

/// Empty virtual slot 60 - `blr`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042D40`.
/// - Extent: `0x80042D40..0x80042D44` (4 bytes); twelve padding bytes follow.
/// - Table: slot 60 of the `0x80307910` vtable (array word 59, `0x80307A08`).
///
/// # Confidence
/// high - the only word is `0x4E800020`.
pub unsafe fn noop_80042d40() {}

// ---------------------------------------------------------------------------
// slot 61 - 0x80042D60: two-axis move, then Wait or Go
// ---------------------------------------------------------------------------

/// Moves the two axis targets toward `+0x3D0`/`+0x3D4` by `0.25` per call and
/// selects `StateID_Wait` or `StateID_Go` from the two arrival flags.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042D60`.
/// - Extent: `0x80042D60..0x80042E10` (176 bytes, 44 instructions).
/// - Table: slot 61 of the `0x80307910` vtable (array word 60, `0x80307A0C`).
/// - Prologue: `stwu r1,-0x10(r1)`; `mflr r0`; `lfs f2,-0x78E0(r2)`;
///   `stw r0,0x14(r1)`; `stw r31,0xC(r1)`; `stw r30,0x8(r1)`.
/// - Constants: `r2 - 0x78E0` -> `0x8042B7A0` = `0.25f`; the two movers are
///   `0x8015F470(actor + 0xAC, +0x3D0, 0.25)` and
///   `0x8015F470(actor + 0xB0, +0x3D4, 0.25)`.
///
/// # Arguments
/// - `this`: actor; `+0xAC`/`+0xB0` are the moved floats, `+0x3D0`/`+0x3D4`
///   their targets, `+0x3D9`/`+0x3DA` the state bytes.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two float stores inside the mover, then one state-machine `+0x18` call:
/// `Wait` (`0x8035400C`) when `current > next` and both movers reported
/// arrival, otherwise `Go` (`0x8035404C`).
///
/// # Safety
/// `this` must be live through `+0x3DC` and hold a valid state machine at
/// `+0x394`.
///
/// # Confidence
/// high - both movers, the shared clamp, the compare and the two descriptors
/// are literal.
pub unsafe fn move_toward_target_select_wait_go_80042d60(this: usize) {
    let first = d282_move_toward(this + 0xAC, PlUnk80307930::at(this).unk_3d0());
    let second = d282_move_toward(this + 0xB0, PlUnk80307930::at(this).unk_3d4());
    if PlUnk80307930::at(this).unk_3da() > PlUnk80307930::at(this).unk_3d9() {
        if first != 0 && second != 0 {
            d282_change_state(this, D282_STATE_WAIT);
        }
        return;
    }
    d282_change_state(this, D282_STATE_GO);
}

// ---------------------------------------------------------------------------
// slot 62 - 0x80042D50: empty virtual
// ---------------------------------------------------------------------------

/// Empty virtual slot 62 - `blr`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042D50`.
/// - Extent: `0x80042D50..0x80042D54` (4 bytes); twelve padding bytes follow.
/// - Table: slot 62 of the `0x80307910` vtable (array word 61, `0x80307A10`).
///
/// # Confidence
/// high - the only word is `0x4E800020`.
pub unsafe fn noop_80042d50() {}

// ---------------------------------------------------------------------------
// slot 63 - 0x80042E10: empty virtual
// ---------------------------------------------------------------------------

/// Empty virtual slot 63 - `blr`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042E10`.
/// - Extent: `0x80042E10..0x80042E14` (4 bytes); twelve padding bytes follow.
/// - Table: slot 63 of the `0x80307910` vtable (array word 62, `0x80307A14`).
///
/// # Confidence
/// high - the only word is `0x4E800020`.
pub unsafe fn noop_80042e10() {}

// ---------------------------------------------------------------------------
// slot 64 - 0x80042E30: change to MoveForever when the state caught up
// ---------------------------------------------------------------------------

/// Changes to `StateID_MoveForever` unless the current state byte already
/// exceeds the pending one.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042E30`.
/// - Extent: `0x80042E30..0x80042E58` (40 bytes, 10 instructions); the `blr`
///   word at `0x80042E58` belongs to a separate stub outside the table.
/// - Table: slot 64 of the `0x80307910` vtable (array word 63, `0x80307A18`).
/// - This is [`change_state_go_unless_3da_above_3d9_80042c90`] with the descriptor `0x8035410C` instead of Go.
///
/// # Arguments
/// - `this`: actor; `+0x394` state machine, `+0x3D9`/`+0x3DA` state bytes.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One state-machine `+0x18` call when the guard passes.
///
/// # Safety
/// `this` must be a live actor with a readable state machine at `+0x394`.
///
/// # Confidence
/// high - the body is word-for-word [`change_state_go_unless_3da_above_3d9_80042c90`] apart from the descriptor.
pub unsafe fn change_state_move_forever_unless_3da_above_3d9_80042e30(this: usize) {
    if PlUnk80307930::at(this).unk_3da() > PlUnk80307930::at(this).unk_3d9() {
        return;
    }
    d282_change_state(this, D282_STATE_MOVE_FOREVER);
}

// ---------------------------------------------------------------------------
// slot 65 - 0x80042E20: empty virtual
// ---------------------------------------------------------------------------

/// Empty virtual slot 65 - `blr`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042E20`.
/// - Extent: `0x80042E20..0x80042E24` (4 bytes); twelve padding bytes follow.
/// - Table: slot 65 of the `0x80307910` vtable (array word 64, `0x80307A1C`).
///
/// # Confidence
/// high - the only word is `0x4E800020`.
pub unsafe fn noop_80042e20() {}

// ---------------------------------------------------------------------------
// slot 66 - 0x80042E60: empty virtual
// ---------------------------------------------------------------------------

/// Empty virtual slot 66 - `blr`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042E60`.
/// - Extent: `0x80042E60..0x80042E64` (4 bytes); twelve padding bytes follow.
/// - Table: slot 66 of the `0x80307910` vtable (array word 65, `0x80307A20`).
///
/// # Confidence
/// high - the only word is `0x4E800020`.
pub unsafe fn noop_80042e60() {}

// ---------------------------------------------------------------------------
// slot 67 - 0x80042E80: tail branch to the position integrator
// ---------------------------------------------------------------------------

/// Tail branch to [`d_base_actor_pos_move_8006cd40`] (integrate the velocity into the position).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042E80`.
/// - Extent: `0x80042E80..0x80042E84` (4 bytes, one `b`); twelve padding bytes
///   follow.
/// - Table: slot 67 of the `0x80307910` vtable (array word 66, `0x80307A24`).
/// - Branch: `b 0x8006CD40` (offset `0x00029EC0`), which forwards `this` in
///   `r3` unchanged.
///
/// # Arguments
/// - `this`: actor advanced by the velocity triple at `+0xE8`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be live through `+0xF0`.
///
/// # Confidence
/// high - the branch destination is the already-translated [`d_base_actor_pos_move_8006cd40`].
pub unsafe fn d_base_actor_pos_move_8006cd40_thunk(this: usize) {
    d_base_actor_pos_move_8006cd40(this);
}

// ---------------------------------------------------------------------------
// slot 68 - 0x80042E70: empty virtual
// ---------------------------------------------------------------------------

/// Empty virtual slot 68 - `blr`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042E70`.
/// - Extent: `0x80042E70..0x80042E74` (4 bytes); twelve padding bytes follow.
/// - Table: slot 68 of the `0x80307910` vtable (array word 67, `0x80307A28`).
///
/// # Confidence
/// high - the only word is `0x4E800020`.
pub unsafe fn noop_80042e70() {}

// ---------------------------------------------------------------------------
// slot 69 - 0x80042E90: empty virtual
// ---------------------------------------------------------------------------

/// Empty virtual slot 69 - `blr`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042E90`.
/// - Extent: `0x80042E90..0x80042E94` (4 bytes); twelve padding bytes follow.
/// - Table: slot 69 of the `0x80307910` vtable (array word 68, `0x80307A2C`).
///
/// # Confidence
/// high - the only word is `0x4E800020`.
pub unsafe fn noop_80042e90() {}

// ---------------------------------------------------------------------------
// slot 70 - 0x80042EB0: empty virtual
// ---------------------------------------------------------------------------

/// Empty virtual slot 70 - `blr`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042EB0`.
/// - Extent: `0x80042EB0..0x80042EB4` (4 bytes); twelve padding bytes follow.
/// - Table: slot 70 of the `0x80307910` vtable (array word 69, `0x80307A30`).
///
/// # Confidence
/// high - the only word is `0x4E800020`.
pub unsafe fn noop_80042eb0() {}

// ---------------------------------------------------------------------------
// slot 71 - 0x80042EA0: empty virtual
// ---------------------------------------------------------------------------

/// Empty virtual slot 71 - `blr`, the last word of the table.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042EA0`.
/// - Extent: `0x80042EA0..0x80042EA4` (4 bytes); twelve padding bytes follow
///   up to `0x80042EB0`.
/// - Table: slot 71 of the `0x80307910` vtable (array word 70, `0x80307A34`),
///   the last implemented slot before the `"g3d/obj_dokan.brres"` string.
///
/// # Confidence
/// high - the only word is `0x4E800020`.
pub unsafe fn noop_80042ea0() {}

// ===========================================================================
// Wave 286, lane B - the shared inherited slot-11 hook
// ===========================================================================

/// Empty inherited virtual hook of the two world-map cursor vtables.
///
/// The body is one unconditional branch to `0x80162210`, whose only word is
/// `bclr 20,0`, so neither the receiver nor any argument is read and `r3` keeps
/// the caller's value. Slots 0, 3, 6, 9, 16 and the adjacent descriptor word of
/// both `0x803227B0` and `0x80322EF0` are overridden in
/// [`crate::game::worldmap`]; this slot is not.
///
/// # Original (untabled)
/// - Address: `0x8006C650`, 4 B (`b 0x80162210`); twelve zero padding bytes up
///   to `0x8006C660`, the base-class name getter
/// - Table: slot 11 of `0x803227B0` and of `0x80322EF0`, vtable offset `+0x34`
/// - Not in `functions.tsv`; no Ghidra export
/// - Target chain: `0x80162210` is a lone `4E800020 bclr 20,0`, also reached
///   through the three-hop chain documented in
///   [`crate::engine::dsys::noop_800f29e0`]
///
/// # Arguments
/// None read.
///
/// # Returns
/// Nothing; `r3` is left untouched.
///
/// # Side effects
/// None.
///
/// # Safety
/// Callable with any register state.
///
/// # Confidence
/// high - one branch word and a one-instruction `blr` leaf.
pub unsafe fn noop_8006c650() {}


// ===========================================================================
// Wave 287, lane E (`_E287`) - gap batch 17: one `0x80064B50` player scan
// ===========================================================================
//
// One untabled gap body from `work/wave266/e_candidates.tsv`, re-verified
// against `work/dol/main.elf` with the wave-287 documented extent set.
// Selection: `work/wave287/e_pick.mjs`; re-walk: `work/wave287/e_verify.mjs`;
// disassembly: `work/wave287/e_dis2.txt`; reach: `work/wave287/e_refs.mjs`.
//
// The body sits between the `enemies` outlier `0x80064B10` and the player
// accessors `0x80064BE0`/`0x80064BF0`; every other body in `0x80064B00..` is
// owned by this module, so it belongs here.

/// Returns whether any of the four player slots uses `this`'s character byte.
///
/// Scans the four player slots through [`da_py_mng_get_player`]. A non-null slot whose
/// `+0x349` character byte equals `this`'s `+0x349` byte makes the result `1`;
/// otherwise the function answers `0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80064B50`.
/// - Extent: `0x80064B50..0x80064BBC` (108 bytes, 27 words), ending at the
///   `blr` at `0x80064BB8`; one zero word follows at `0x80064BBC` and
///   `0x80064BC0` starts a 2-instruction tail thunk.
/// - Reach: no `b`/`bl` and no data word in the main image; `d_enemiesNP` calls
///   it from `0x80A66D20`.
/// - Observed: `9421FFF0 stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `stw r31,0xC(r1)`; `li r31,0`; `stw r30,0x8(r1)`; `mr r30,r3`;
///   loop `mr r3,r31`; `bl 0x8005F900`; `cmpi cr0,r3,0`;
///   `4182001C bc 12,2` (`bt cr0.eq`, empty slot); `lbz r3,0x349(r3)`;
///   `lbz r0,0x349(r30)`; `7C030040 cmpl cr0,r3,r0`;
///   `4082000C bc 4,2` (`bne`, different character); `li r3,1`; `b` to the
///   epilogue; `addi r31,r31,1`; `cmpi cr0,r31,4`;
///   `4180FFD0 bc 12,0` (`bt cr0.lt`, loop); `li r3,0`; epilogue;
///   `4E800020 blr`.
/// - Polarity: `bt cr0.eq` skips a null slot and `bne` skips a slot with a
///   different byte, so only a live slot with the same character byte reaches
///   the `1` arm.
/// - Decoder note: the slot comparison is `cmpl` (unsigned) but only equality
///   is tested, so the signedness is immaterial.
/// - Evidence: `work/wave287/e_dis2.txt`, `work/wave287/e_ops.txt`,
///   `work/wave287/e_refs.txt`.
///
/// # Arguments
/// - `this`: actor whose `+0x349` character byte is the reference value.
///
/// # Returns
/// `1` when at least one player slot has the same character byte, else `0`.
///
/// # Side effects
/// Up to four [`da_py_mng_get_player`] lookups; no writes.
///
/// # Safety
/// `this` must be readable at `+0x349` and the player table must be valid.
///
/// # Confidence
/// high - the four-slot bound, the null guard, the two byte loads and both
/// returns are literal; `+0x349` is the documented character byte used by the
/// `d_basesNP` duplicate-character checks.
pub unsafe fn any_player_uses_same_character_80064b50(this: usize) -> u32 {
    let character = DActor::at(this as usize).unk_349();
    for index in 0..4u32 {
        let player = da_py_mng_get_player(index as usize) as usize;
        if player != 0 && DActor::at(player as usize).unk_349() == character {
            return 1;
        }
    }
    0
}

// ===========================================================================
// Wave 291 lane E (`_E291`) - two player leaves of the gap batch
// ===========================================================================
//
// Both bodies come from `work/wave266/e_candidates.tsv` and were re-picked by
// `work/wave291/e_pick.mjs` after the 247 already-covered candidates and the
// three deferred addresses (`0x800211B0`, `0x800D03A0`, `0x8002B260`) were
// removed. Each is 116 bytes, starts with `9421xxxx` (`stwu r1,-N(r1)`),
// reproduces its measured extent with `bad = 0`, ends on exactly one `blr`, has
// no extent overlap and is not the target of a pointer run.
//
// Existing module helpers are reused: [`da_py_mng_get_player`],
// `call_actor_slot1`, `call_actor_slot_f32_ret`, `read_f32` and `write_f32`.

// ---------------------------------------------------------------------------
// 0x8004A7B0 - copy the transform with the `+0x3AC` correction
// ---------------------------------------------------------------------------

/// Copies the actor's transform triple to `dst`, subtracting the `+0x3AC`
/// virtual answer from the middle word.
///
/// `dst[0] = actor[+0xAC]`, `dst[1] = actor[+0xB0] - vcall(actor, +0x3AC)` and
/// `dst[2] = actor[+0xB4]`. The third word is latched **before** the virtual
/// call; the first two are read after it, exactly as the image orders the
/// loads.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export for `0x8004A7B0`.
/// - Extent: `0x8004A7B0..0x8004A824` (116 bytes, 29 words), ending at the
///   `blr` at `0x8004A820`; one zero word fills `0x8004A824..0x8004A828` and
///   `0x8004A830` is [`da_pl_base_initialize_state_cloud`].
/// - Reach: no `b`/`bl` and no data word in the main image; `d_enemiesNP`
///   calls it from `0x80A92E60`, `0x80A930C4`, `0x80A930EC`, `0x80A93114`
///   and `0x80A93310`.
/// - Table: none.
/// - Observed: `9421FFE0 stwu r1,-0x20(r1)`; `mflr r0`; `stw r0,0x24(r1)`;
///   `stfd f31,0x10(r1)`; `F3E10018 psq_st f31,0x18(r1),0,0`;
///   `stw r31,0xC(r1)`; `mr r31,r4`; `stw r30,0x8(r1)`; `mr r30,r3`;
///   `mr r3,r31`; `lwz r12,0x60(r31)`; `lfs f31,0xB4(r4)`;
///   `lwz r12,0x3AC(r12)`; `mtspr CTR,r12`; `4E800421 bcctrl 20,0`;
///   `lfs f0,0xB0(r31)`; `lfs f2,0xAC(r31)`; `fsubs f0,f0,f1`;
///   `stfs f2,0(r30)`; `stfs f0,4(r30)`; `stfs f31,8(r30)`;
///   `E3E10018 psq_l f31,0x18(r1),0,0`; `lfd f31,0x10(r1)`;
///   `lwz r31,0xC(r1)`; `lwz r30,0x8(r1)`; `lwz r0,0x24(r1)`;
///   `mtlr r0`; `addi r1,r1,0x20`; `4E800020 blr`.
/// - Polarity: no conditional branch; the only control transfer is the
///   `bcctrl` call, which the walker counts as a call and falls through.
/// - Decoder note: `F3E10018`/`E3E10018` are opcode-60 `psq_st` and opcode-56
///   `psq_l` at `W=0, I=0`, saving the single-precision half of `f31` beside
///   the `stfd`/`lfd` pair. They are register-save noise, not GQR arithmetic.
///
/// # Arguments
/// * `dst` - three-`f32` destination buffer (`r30`).
/// * `actor` - actor whose `+0xAC`/`+0xB0`/`+0xB4` triple is copied (`r31`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One class-virtual call through `+0x60` slot `+0x3AC` and three `f32`
/// stores.
///
/// # Safety
/// `dst` must allow 12 writable bytes; `actor` must carry a live class vtable
/// at `+0x60` whose `+0x3AC` entry is callable.
///
/// # Confidence
/// high - the three source offsets, the virtual slot and the three stores are
/// literal; the slot's default answer is [`da_pl_base_get_cloud_offset_y`]'s constant `0.0f`.
///
/// Symbol: `daPlBase_c::getCloudPos()`
pub unsafe fn da_pl_base_get_cloud_pos(dst: usize, actor: usize) {
    let height = DBaseActor::at(actor as usize).pos().z();
    let correction = call_actor_slot_f32_ret(actor, 0x3AC);
    MVec3::at(dst).set_x(DBaseActor::at(actor as usize).pos().x());
    MVec3::at(dst).set_y(DBaseActor::at(actor as usize).pos().y() - correction);
    MVec3::at(dst).set_z(height);
}

// ---------------------------------------------------------------------------
// 0x80060090 - first interactive player slot
// ---------------------------------------------------------------------------

/// Returns the first of the four player slots whose class vtable slot `+0xE0`
/// reports set, or `0` when none does.
///
/// This is the early-exit twin of [`da_py_mng_get_item_kinopio_num`], which counts the same
/// predicate over all four slots instead of returning the first match.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export for `0x80060090`.
/// - Extent: `0x80060090..0x80060104` (116 bytes, 29 words), ending at the
///   `blr` at `0x80060100`; one zero word fills `0x80060104..0x80060108` and
///   `0x80060110` is a separate body.
/// - Reach: no `b` and no data word; `d_basesNP` calls it from `0x8067532C`
///   and `d_enemiesNP` from `0x80A68760`.
/// - Table: none.
/// - Observed: `9421FFF0 stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `stw r31,0xC(r1)`; `stw r30,0x8(r1)`; `li r30,0`; head `mr r3,r30`;
///   `4BFFF855 bl 0x8005F900`; `cmpi cr0,r3,0`; `mr r31,r3`;
///   `41820024 bc 12,2`; `lwz r12,0x60(r3)`; `lwz r12,0xE0(r12)`;
///   `mtspr CTR,r12`; `4E800421 bcctrl 20,0`; `cmpi cr0,r3,0`;
///   `4182000C bc 12,2`; `mr r3,r31`; `b 0x800600EC`; increment
///   `addi r30,r30,1`; `cmpi cr0,r30,4`; `4180FFC4 bc 12,0`;
///   `li r3,0`; epilogue; `4E800020 blr`.
/// - Polarity: both `4182xxxx` words are `bc 12,2` (`bt cr0.eq`): a null slot
///   or a zero `+0xE0` answer falls to the increment. `4180FFC4` is
///   `bc 12,0` (`bt cr0.lt`): the loop repeats while `index < 4`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The first matching player word, or `0`.
///
/// # Side effects
/// Up to four [`da_py_mng_get_player`] lookups and four class-vtable calls.
///
/// # Safety
/// Every non-zero [`da_py_mng_get_player`] result must carry a live class vtable at
/// `+0x60` with a readable `+0xE0` entry.
///
/// # Confidence
/// high - the loop counter, both guards, the early return and the increment
/// are literal; the callee and slot are the same pair as [`da_py_mng_get_item_kinopio_num`].
///
/// Symbol: `daPyMng_c::getItemKinopio()`
pub unsafe fn da_py_mng_get_item_kinopio() -> usize {
    for index in 0..4u32 {
        let player = da_py_mng_get_player(index as usize) as usize;
        if player != 0 && call_actor_slot1(player, 0xE0) != 0 {
            return player;
        }
    }
    0
}

// ===========================================================================
// Wave 292 lane A (`_A292`): the seven uncovered methods of the ice-lift
// (`lift_ice_ashiba`) actor vtable `0x80306F78`
// ===========================================================================
//
// ## Shape and identity
//
// `0x80306F78`/`0x80306F7C` are zero and `0x80306F80..0x80307060` is a
// fifty-seven-word method array. The installed pointer is the header, so the
// class dispatches through `[[this+0x60] + 8 + 4*slot]`; slot 56 (the last
// populated slot) lives at header `+0xE8`. The data block immediately before
// the header is the model/name block of this class:
//
// ```text
// 0x80306E40..0x80306F4C  thirteen "lift_ice_ashiba_WxH" model names
// 0x80306F4C  "g3d/lift_ice_ashiba.brres"  ends 0x80306F68
// 0x80306F68  "lift_ice_ashiba"            ends 0x80306F78
// 0x80306F78  0x00000000 0x00000000        this header
// 0x80306F80  fifty-seven method words     ends 0x80307064
// 0x80307064  0x00000000 (pure slot 57)
// 0x80307068  0x00000000
// 0x8030706C  0x00000000
// 0x80307070  the next class block
// ```
//
// The class is the ice-lift family already represented in this module by
// [`call_back_f_80042480`] and [`create_mdl_80042650`], which builds the
// `g3d/lift_ice_ashiba.brres` model into `+0x3EC` and the render node into
// `+0x3F0`. Three constructors in `d_basesNP` install this header at
// `object + 0x60` and then overwrite it with a derived table:
//
// | constructor | object size | intermediate store | final table |
// |---|---|---|---|
// | `0x80691450` | `0x508` | `0x80691478..0x80691484` | `0x807EFCFC` |
// | `0x806917C0` | `0x538` | `0x806917EC..0x806917F8` | `0x807EFDF4` |
// | `0x80691BB0` | `0x508` | `0x80691BD8..0x80691BE4` | `0x807EFEEC` |
//
// Each store is `lis r4,0x8030` / `addi r4,r4,28536` (`0x6F78`) /
// `stw r4,96(r31)`. The three derived tables are contiguous in `d_basesNP`,
// extend the base array with one further slot (`+0xEC`), and are followed
// directly by the state-name block `daIceAshibaWater_c::StateID_*` at
// `0x807F008C..0x807F0174`. That fixes the class family as
// `daIceAshibaWater_c`; the `lift_ice_ashiba` model names at `0x80306E40` are
// its size variants and the thirteen-entry record table at `0x802EE878`
// selects the variant from the low nibble of the spawn parameter word.
//
// ## Install site (first constructor, `0x80691450`)
//
// | address | instruction | value |
// |---|---|---|
// | `0x80691478` | `lis r4,0x8030` | page base |
// | `0x80691480` | `addi r4,r4,28536` (`0x6F78`) | header |
// | `0x80691484` | `stw r4,96(r31)` | `0x80306F78` into `object + 0x60` |
// | `0x806914A4` | `lis r3,0x807F` + `addi r3,r3,-772` | final `0x807EFCFC` |
//
// ## Containment
//
// The next `functions.tsv` rows around the band are `FUN_80042650`
// (`0x80042650..0x800426F4`) and `FUN_80042970` (`0x80042970..0x800429B4`,
// already translated in `src/game/actors/dokan.rs`). All seven bodies below lie
// outside every `functions.tsv` row and every translated extent
// (`inside=[]`). The nearest previous rows end:
//
// | target | previous row end | gap |
// |---|---|---|
// | `0x80042700` | `0x800426F4` (`FUN_80042650`) | `0xC` |
// | `0x80042870` | `0x800426F4` (`FUN_80042650`) | `0x17C` |
// | `0x800428C0` | `0x800426F4` (`FUN_80042650`) | `0x1CC` |
// | `0x800429C0` | `0x800429B4` (`FUN_80042970`) | `0xC` |
// | `0x800429D0` | `0x800429B4` (`FUN_80042970`) | `0x1C` |
// | `0x800429E0` | `0x800429B4` (`FUN_80042970`) | `0x2C` |
// | `0x800429F0` | `0x800429B4` (`FUN_80042970`) | `0x3C` |
//
// ## Census
//
// | | |
// |---|---|
// | slots / distinct | 57 / 57 |
// | covered before this lane | 50 (9 `functions.tsv` rows, all ledgered: 8 `game::player`, 1 `game::actors::dokan`; the same 50 have `src` bodies, 41 of them body-only) |
// | uncovered | **7** (4 prologue-shaped + 3 leaves) |
// | prologue-shaped words in the array | 21 (`stwu` + `mflr`) |
// | prologue-shaped uncovered | 4 (`0x80042700`, `0x80042870`, `0x800428C0`, `0x800429F0`) |
// | targets outside main-DOL text | 0 |
// | interior-label slots | 0 |
// | bodies below / bytes | 7 / 744 |
//
// Forty-five of the fifty-seven targets are shared with the `obj_dokan` base
// table `0x80306D60` handled by lane A's other half; the seven uncovered
// targets here are **not** shared with that table. Slots 54-56 are the three
// `blr` leaves below; slot 57 at header `+0xEC` is zero in the base array and
// implemented only by the derived tables.
//
// ## Extent rule
//
// Extents were measured with `work/wave292/a_vt.mjs` and the raw bodies were
// read with `work/wave292/a_dis.mjs`. `bcctrl` and conditional `bc`/`bclr`
// fall through; an unconditional `bclr 20,0`, unconditional `bcctr`, `bctr` or
// a forward `b` out of the body ends a path. Every prologue-shaped extent below
// closes on the returning `bclr`; the three leaves are single `blr` words.
//
// ## Scan-first
//
// None of the seven addresses had an `fn_<addr>` body, a semantic body, a
// `functions.tsv` row or a ledger row before this lane, and no string in `src/`
// mentions them.

/// `0x802EE878` - thirteen 16-byte `lift_ice_ashiba` size records. Entry `k`
/// holds `f32 height` at `+0`, `f32 width` at `+4`, the animation name pointer
/// at `+8` and a flag byte at `+0xC`. Index 6 is the only record whose flag is
/// non-zero. The table is read by [`ice_lift_init_80042700`] after clamping the spawn
/// nibble below `0xD`.
pub(crate) const A292_SIZE_RECORD_TABLE_802EE878: usize = 0x802E_E878;

/// `0x8042B788` (`r2 - 0x78F8`) - `80.0f`, the base lift size.
pub(crate) const A292_F32_EIGHTY_8042B788: usize = 0x8042_B788;

/// `0x8042B784` (`r2 - 0x78FC`) - `0.5f`, the factor applied to the base size
/// and then to itself for the `0.25` layer extent.
pub(crate) const A292_F32_HALF_8042B784: usize = 0x8042_B784;

/// Runs virtual entry `offset` of `object`'s header.
///
/// The original always folds
/// the header's `+8` array base into the displacement, so `offset` is the raw
/// header-relative value (`0xE0`, `0xE4`, `0x14`).
///
/// # Safety
/// `object` must hold a live vtable header and the entry must be a `this`-only
/// method.
#[inline]
pub(crate) unsafe fn a292_call_entry(object: usize, offset: usize) -> u32 {
    let vtable = platform::read_u32(object) as usize;
    let entry = platform::read_u32(vtable + offset) as usize;
    platform::call1(entry, object as u32)
}

// ---------------------------------------------------------------------------
// slot 0 - 0x80042700
// ---------------------------------------------------------------------------

/// Initialises an ice-lift actor: selects the size record, writes the
/// transform/scale block, builds the model, bootstraps the scroll layer and
/// runs the class spawn hook.
///
/// The spawn nibble `params & 0xF` indexes the thirteen-entry record table at
/// `0x802EE878`; values `0xD` and above clamp to entry 0. The record supplies
/// the height/width pair, the animation name and the flag byte. The body sets
/// `+0xB4/+0x324` to `0.5 * 80 = 40`, `+0x320` to `0`, advances `+0xAC` by 40,
/// stores the record dimensions at `+0x318/+0x31C`, and calls
/// [`create_mdl_80042650`] with the record animation. It then bootstraps the `+0x3FC`
/// scroll layer with the callbacks `0x80042480`, `0x80042500` and `0x80042550`,
/// installs the three `+0x448/+0x44C/+0x450` handlers, sets flags
/// `0x00400004` in `+0x4CC`, links the layer, stores the record byte at
/// `+0x4E0` and dispatches virtual `+0xE0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80042700`.
/// - Extent: `0x80042700..0x80042868` (360 bytes, 90 words); two zero words
///   follow, then [`call_vslot_e4_and_calc_bg_ctr_80042870`] at `0x80042870`.
/// - Table: slot 0 of the `0x80306F80` array (header `0x80306F78`; word
///   `0x80306F80`, header offset `+0x08`).
/// - Observed: `stwu r1,-48(r1)`; `mflr r0`; `stfd f31/psq_st f31` and the
///   same pair for `f30`; `stw r31/30`; `lwz r0,4(r3)` + `rlwinm 0,28,31` +
///   `cmpli 0xD` + conditional `li r0,0`; `lis r4,0x802F` +
///   `addi r4,r4,-6024` (`0x802EE878`) + `rlwinm r0,4` + `lfsx f31` +
///   `add r31,r4,r0`; `lfs f30,4(r31)`; `lfs f2,0xAC`; `stfs` to
///   `+0xB4/+0x320/+0xAC/+0x324/+0x318/+0x31C`; `bl 0x80042650`;
///   `lis/addi` of `0x80042480`, `0x80042500`, `0x80042550`; `bl 0x8007FA40`;
///   `lis/addi` of `0x800425D0`, `0x800425F0`, `0x80042610` stored at
///   `+0x448/+0x44C/+0x450`; `oris r0,0x40` + `ori r0,4` on `+0x4CC`;
///   `bl 0x8007F900`; `lbz r0,12(r31)` + `stb r0,0x4E0`; `lwz r12,0x60(this)` +
///   `lwz r12,0xE0(r12)` + `bctrl`; `li r3,1`; epilogue; `bclr`.
///
/// # Arguments
/// - `this`: ice-lift actor. Reads `+0x04` (spawn params), `+0x60` (vtable)
///   and `+0xAC`; writes the `+0x318..+0x324` block, `+0x448..+0x450`,
///   `+0x4CC` and `+0x4E0`.
///
/// # Returns
/// `1`, the successful-step convention of this table.
///
/// # Side effects
/// Builds the model and animation node, allocates and links a scroll layer, and
/// runs one class virtual.
///
/// # Safety
/// `this` must own a writable `+0x3D0` scratch block and the global scroll list
/// must be initialised; the virtual at `+0xE0` must be callable.
///
/// # Confidence
/// high - every offset, table address, callback pointer and mask is literal.
pub unsafe fn ice_lift_init_80042700(this: usize) -> u32 {
    let raw = FBase::at(this as usize).params() & 0x0F;
    let index = if raw >= 0x0D { 0 } else { raw } as usize;
    let record = A292_SIZE_RECORD_TABLE_802EE878 + index * 0x10;

    let height = ActUnk8001d1d0Record::at(record as usize).unk_0();
    let width = ActUnk8001d1d0Record::at(record as usize).unk_4();
    let animation = ActUnk8001d1d0Record::at(record as usize).unk_8() as usize;
    let flag = ActUnk8001d1d0Record::at(record as usize).unk_c();

    let half = read_f32(A292_F32_HALF_8042B784);
    let offset = half * read_f32(A292_F32_EIGHTY_8042B788);

    DBaseActor::at(this as usize).pos().set_z(offset);
    DActor::at(this as usize).visible_offset().set_x(0.0);
    DBaseActor::at(this as usize).pos().set_x(DBaseActor::at(this as usize).pos().x() + offset);
    DActor::at(this as usize).visible_offset().set_y(offset);
    DActor::at(this as usize).visible_size().set_x(height);
    DActor::at(this as usize).visible_size().set_y(width);

    create_mdl_80042650(this, animation);

    let quarter = half * half;
    crate::game::stage::d_bg_ctr_set_rect(
        quarter as f64,
        width as f64,
        quarter as f64,
        0.0,
        (this + 0x3FC) as u32,
        this as u32,
        0x8004_2480,
        0x8004_2500,
        0x8004_2550,
        3,
        0,
        0,
    );
    crate::game::layouts::PlUnk80042700::at(this as usize).set_unk_448(f32::from_bits(0x8004_25D0));
    crate::game::layouts::PlUnk80042700::at(this as usize).set_unk_44c(0x8004_25F0u32 as i32);
    crate::game::layouts::PlUnk80042700::at(this as usize).set_unk_450(f32::from_bits(0x8004_2610));
    PlUnk80042700::at(this).set_unk_4cc(PlUnk80042700::at(this).unk_4cc() | 0x0040_0004);
    crate::game::stage::d_bg_ctr_entry(this + 0x3FC);
    PlUnk80042700::at(this).set_unk_4e0(flag);
    call_actor_slot1(this, 0xE0);
    1
}

// ---------------------------------------------------------------------------
// slot 6 - 0x80042870
// ---------------------------------------------------------------------------

/// Runs the class end hook, then rebuilds the scroll layer's masks.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80042870`.
/// - Extent: `0x80042870..0x800428B4` (68 bytes, 17 words); three zero words
///   follow, then [`update_model_matrix_800428c0`] at `0x800428C0`.
/// - Table: slot 6 of the `0x80306F80` array (word `0x80306F98`, header offset
///   `+0x20`).
/// - Observed: `stwu r1,-16(r1)`; `mflr r0`; `stw r0,20(r1)`;
///   `stw r31,12(r1)`; `mr r31,r3`; `lwz r12,0x60(r3)` +
///   `lwz r12,0xE4(r12)` + `mtlr` + `bctrl`; `addi r3,r31,0x3FC` +
///   `bl 0x8007FDA0`; `li r3,1`; epilogue; `bclr`.
///
/// # Arguments
/// - `this`: ice-lift actor; `+0x3FC` scroll layer, `+0xE4` virtual.
///
/// # Returns
/// `1`, the successful-step convention of this table.
///
/// # Side effects
/// Runs one class virtual and rebuilds one scroll layer.
///
/// # Safety
/// `this` must hold a valid vtable and a registered `+0x3FC` layer.
///
/// # Confidence
/// high - the virtual displacement and both call targets are literal.
pub unsafe fn call_vslot_e4_and_calc_bg_ctr_80042870(this: usize) -> u32 {
    call_actor_slot1(this, 0xE4);
    crate::game::stage::d_bg_ctr_calc(this + 0x3FC);
    1
}

// ---------------------------------------------------------------------------
// slot 9 - 0x800428C0
// ---------------------------------------------------------------------------

/// Refreshes the model transform from the actor position and three angles,
/// then runs the animation-node virtual.
///
/// The body writes the `+0x7C` translation matrix from `+0xAC..+0xB4`, stores
/// the `+0x4E0` flag byte as a halfword id and feeds it to
/// [`crate::resource::registry::m_mtx_yrot_m`], feeds `+0x100` to
/// [`crate::ui::lyt::m_mtx_xrot_m`] and `+0x104` to
/// [`crate::resource::registry::m_mtx_zrot_m`], copies the matrix and the
/// `+0xDC` vector into the `+0x3F0` node, and dispatches virtual `+0x14` on that
/// node.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800428C0`.
/// - Extent: `0x800428C0..0x80042970` (176 bytes, 44 words); this extent ends
///   exactly at the `functions.tsv` row `FUN_80042970`.
/// - Table: slot 9 of the `0x80306F80` array (word `0x80306FA4`, header offset
///   `+0x2C`).
/// - Observed: `stwu r1,-32(r1)`; `mflr r0`; `stw r0,36(r1)`;
///   `stw r31,28(r1)`; `mr r31,r3`; `lfs f1/f2/f3` from `+0xAC/+0xB0/+0xB4`;
///   `addi r3,r3,0x7C` + `bl 0x801C0BD0`; `lha r5,0x102` (result discarded);
///   `lbz r0,0x4E0` + `sraw r5,r0,r0` (discarded) + `sth r0,16(r1)` +
///   `bl 0x8016EDD0`; `lhz r0,0x100` + `sth r0,12(r1)` + `bl 0x8016ECB0`;
///   `lhz r0,0x104` + `sth r0,8(r1)` + `bl 0x8016EEF0`;
///   `addi r3,r31,0x3F0` + `addi r4,r31,0x7C` + `bl 0x8016A170`;
///   `addi r3,r31,0x3F0` + `addi r4,r31,0xDC` + `bl 0x8016A150`;
///   `lwz r12,0x3F0(r31)` + `lwz r12,0x14(r12)` + `bctrl`; `li r3,1`;
///   epilogue; `bclr`.
///
/// # Arguments
/// - `this`: ice-lift actor with the position at `+0xAC`, the angles at
///   `+0x100/+0x102/+0x104`, the flag at `+0x4E0`, the matrix at `+0x7C`, the
///   source vector at `+0xDC` and the animation node at `+0x3F0`.
///
/// # Returns
/// `1`, the successful-step convention of this table.
///
/// # Side effects
/// Rewrites the matrix and three registry ids, then runs one node virtual.
///
/// # Safety
/// `this` must be live; the registry helpers dereference `+0x7C` and the node
/// must hold a valid vtable.
///
/// # Confidence
/// high - every offset and call target is literal; the two discarded loads
/// (`+0x102` and the `sraw`) are compiler artifacts of the same sequence.
pub unsafe fn update_model_matrix_800428c0(this: usize) -> u32 {
    crate::runtime::dvd::psmtx_trans(
        DBaseActor::at(this as usize).pos().x(),
        DBaseActor::at(this as usize).pos().y(),
        DBaseActor::at(this as usize).pos().z(),
        this + 0x7C,
    );

    let mut flag = crate::platform::GuestLocal::new( PlUnk80042700::at(this).unk_4e0() as u16);
    crate::resource::registry::m_mtx_yrot_m(
        (this + 0x7C) as u32,
        (flag.as_mut_ptr() as *mut u16) as usize,
    );

    let mut angle = crate::platform::GuestLocal::new( (DBaseActor::at(this as usize).angle().x() as u16));
    crate::ui::lyt::m_mtx_xrot_m(this + 0x7C, (angle.as_mut_ptr() as *mut u16) as usize);

    let mut last = crate::platform::GuestLocal::new( (DBaseActor::at(this as usize).angle().z() as u16));
    crate::resource::registry::m_mtx_zrot_m(
        (this + 0x7C) as u32,
        (last.as_mut_ptr() as *mut u16) as usize,
    );

    crate::resource::registry::m3d_scn_leaf_set_local_mtx(this + 0x3F0, (this + 0x7C) as u32);
    crate::resource::registry::m3d_scn_leaf_set_scale_8016a150(this + 0x3F0, this + 0xDC);
    a292_call_entry(this + 0x3F0, 0x14);
    1
}

// ---------------------------------------------------------------------------
// slot 16 - 0x800429F0
// ---------------------------------------------------------------------------

/// Deleting destructor: releases the scroll layer, the animation node and the
/// model scratch block, runs the base release and optionally frees.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800429F0`.
/// - Extent: `0x800429F0..0x80042A70` (128 bytes, 32 words); the following
///   word is the `functions.tsv` row `FUN_80042A70` (already translated in
///   `src/game/actors/dokan.rs`).
/// - Table: slot 16 of the `0x80306F80` array (word `0x80306FC0`, header offset
///   `+0x48`).
/// - Observed: `stwu r1,-16(r1)`; `mflr r0`; `cmpwi cr0,r3,0` (null returns
///   the null receiver); `stw r0,20(r1)`; `mr r31,r4`; `mr r30,r3`;
///   `addi r3,r3,0x3FC` + `li r4,-1` + `bl 0x8007F810`;
///   `addi r3,r30,0x3F0` + `li r4,-1` + `bl 0x8016A340`;
///   `addi r3,r30,0x3D0` + `li r4,-1` + `bl 0x80069060`;
///   `mr r3,r30` + `li r4,0` + `bl 0x800671B0`;
///   `cmpwi cr0,r31,0` + `bc 4,1` (skip the free when `destroy <= 0`);
///   `mr r3,r30` + `bl 0x80162920`; epilogue; `bclr`.
///
/// # Arguments
/// - `this`: object being destroyed; `+0x3FC` layer, `+0x3F0` node, `+0x3D0`
///   scratch block.
/// - `destroy`: `> 0` requests the heap free after the release chain.
///
/// # Returns
/// The receiver, exactly as the original returns `r30`.
///
/// # Side effects
/// Releases three members and may free the object on the game heap.
///
/// # Safety
/// `this` must be null or a live ice-lift actor with the listed members.
///
/// # Confidence
/// high - every offset and callee is literal.
pub unsafe fn destruct_bg_ctr_and_model_actor_800429f0(this: usize, destroy: i32) -> usize {
    if this != 0 {
        crate::game::stage::d_bg_ctr_destruct(this + 0x3FC, -1);
        crate::resource::registry::m3d_smdl_destroy(this + 0x3F0, -1);
        d_heap_allocator_destroy(this + 0x3D0, -1);
        d_actor_state_dtor(this, 0);
        if destroy > 0 {
            crate::resource::registry::f_base_operator_delete(this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// slot 54 - 0x800429C0
// ---------------------------------------------------------------------------

/// Empty virtual hook.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800429C0`.
/// - Extent: `0x800429C0..0x800429C4` (4 bytes, 1 word); three zero words
///   follow, then [`noop_800429d0`] at `0x800429D0`.
/// - Table: slot 54 of the `0x80306F80` array (word `0x80307058`, header offset
///   `+0xE0`).
/// - Observed: `4E800020` (`blr`).
///
/// # Returns
/// None; the incoming `r3` is returned untouched by the original.
///
/// # Safety
/// Always safe; no target memory is touched.
///
/// # Confidence
/// high - the word is exactly a `blr`.
pub unsafe fn noop_800429c0() {}

// ---------------------------------------------------------------------------
// slot 55 - 0x800429D0
// ---------------------------------------------------------------------------

/// Empty virtual hook.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800429D0`.
/// - Extent: `0x800429D0..0x800429D4` (4 bytes, 1 word); three zero words
///   follow, then [`noop_800429e0`] at `0x800429E0`.
/// - Table: slot 55 of the `0x80306F80` array (word `0x8030705C`, header offset
///   `+0xE4`).
/// - Observed: `4E800020` (`blr`).
///
/// # Returns
/// None; the incoming `r3` is returned untouched by the original.
///
/// # Safety
/// Always safe; no target memory is touched.
///
/// # Confidence
/// high - the word is exactly a `blr`.
pub unsafe fn noop_800429d0() {}

// ---------------------------------------------------------------------------
// slot 56 - 0x800429E0
// ---------------------------------------------------------------------------

/// Empty virtual hook.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800429E0`.
/// - Extent: `0x800429E0..0x800429E4` (4 bytes, 1 word); three zero words
///   follow; `0x800429F0` (slot 16) is the next function in the image.
/// - Table: slot 56 of the `0x80306F80` array (word `0x80307060`, header offset
///   `+0xE8`).
/// - Observed: `4E800020` (`blr`).
///
/// # Returns
/// None; the incoming `r3` is returned untouched by the original.
///
/// # Safety
/// Always safe; no target memory is touched.
///
/// # Confidence
/// high - the word is exactly a `blr`.
pub unsafe fn noop_800429e0() {}

// ===========================================================================
// Wave 293 lane C (`_C293`) - the preliminary actor vtable `0x80309938`
// (method array `0x80309940`, the 54-slot pointer run).
//
// The header is the eight-byte `{0, 0}` RTTI/head pair at `0x80309938`; the
// first method slot is `0x80309940` (vtable offset `+0x08`). The table has 64
// slots through `0x80309A40`, the next unrelated header. The first 54 slots
// are one contiguous pointer run (`0x80309940..0x80309A18`); slot 54 is the
// null word `0x80309A18`, then slots 55..62 are `0x800621B0`, `0x80062810`,
// `0x80062820`, `0x80062840`, `0x80062830`, `0x80062850`, `0x80062920`,
// `0x80062910` and slot 63 is null again.
//
// This is the **preliminary** vtable installed at `+0x60` by the REL actor
// constructors before each class swaps in its final vtable: `class_init_8072c9b0`
// (final `0x8080C680`), `class_init_8072cdb0` (final `0x8080C794`) and `class_init_8072d1c0`
// (final `0x8080C8E8`) all write it at `0x8030_9938`. The `main.dol` image has
// no `lis`/`addi` and no raw word naming either `0x80309938` or `0x80309940`,
// so every install site is REL-side. The sibling table at `0x80309A40` is the
// base-class vtable: same slots except the deleting destructor, which is
// [`da_rot_objs_base_destruct`] there and [`destroy_member_arrays_and_free_800621c0`] here.
//
// The run was uncovered in four slots. They are translated below and are all
// in this file's `0x80062xxx` base-actor band:
//
// | slot | table word | vtable offset | target | role |
// |---:|---|---:|---|---|
// | 3 | `0x8030994C` | `+0x14` | `0x800627A0` | walk the `0xE4`-stride layer range (this pass) |
// | 6 | `0x80309958` | `+0x20` | `0x800626A0` | bind-model gate and interface post (this pass) |
// | 10 | `0x80309968` | `+0x30` | `0x80062750` | may-step predicate with a model-handle answer (this pass) |
// | 16 | `0x80309980` | `+0x48` | `0x800621C0` | deleting destructor (this pass) |
// ===========================================================================

/// `0x802DCA98(base, destructor, stride, count)` - runs `destructor` over a
/// fixed-stride array (already documented in [`crate::runtime::cpp`]).
pub(crate) const C293_FN_802DCA98: usize = 0x802D_CA98;

/// `0x80062260(handle, count)` - the destroying callback handed to
/// [`C293_FN_802DCA98`] for the `+0x4D0` record.
pub(crate) const C293_DTOR_80062260: usize = 0x8006_2260;

/// `0x8008F810(handle, count)` - the destroying callback of the `0xE4`-byte
/// `+0x3EC` record.
///
/// The constructor writes the pair `(0x8007F7A0, 0x8008F810)`; the destructor
/// passes only the second member, i.e. the record's own destroying callback.
pub(crate) const C293_DTOR_8008F810: usize = 0x8008_F810;

/// Destroys the two callback records, resets the base actor and frees it.
///
/// This is slot 16 of the preliminary vtable `0x80309938` (vtable offset
/// `+0x48`). It is the destroying destructor of the mid-level actor class that
/// owns the `0xE4`-byte record at `+0x3EC` and the 16-byte record at `+0x4D0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800621C0`.
/// - Extent: `0x800621C0..0x80062254` (148 bytes, 37 instructions), ending at
///   the `blr` at `0x80062250`; `0x80062260` starts 12 bytes later.
/// - Table: slot 16 of `0x80309938` (word `0x80309980`).
/// - Evidence: `work/wave293/c_dis_run2.txt`.
/// - observed calls: `0x802DCA98(this+0x4D0,0x80062260,0x10,1)`;
///   `0x802DCA98(this+0x3EC,0x8008F810,0xE4,1)`; `0x800671B0(this,0)`;
///   `0x80162920(this)` when `destroy > 0` (`bc 4,1` = `ble` over the call).
/// - observed stores: none outside the 16-byte frame; the object is only
///   released, never rewritten.
/// - observed: the `cmpwi r30,0` before `0x800671B0` is the C++ null test that
///   the outer guard already proved, kept as the second `addic.`-style
///   tautology of this family.
///
/// # Arguments
/// - `this`: actor object, or `0` for a no-op.
/// - `destroy`: positive to free the block after the base reset.
///
/// # Returns
/// `this`.
///
/// # Safety
/// `this` must be null or a live actor of this family whose `+0x3EC`/`+0x4D0`
/// records are live and whose callback words are valid entry points.
///
/// # Confidence
/// high - both record bases, both strides, both counts and both guards are
/// literal; the base reset is [`d_actor_state_dtor`].
pub unsafe fn destroy_member_arrays_and_free_800621c0(this: usize, destroy: i32) -> usize {
    if this != 0 {
        crate::runtime::cpp::destroy_arr(this + 0x4D0, C293_DTOR_80062260, 0x10, 1);
        crate::runtime::cpp::destroy_arr(this + 0x3EC, C293_DTOR_8008F810, 0xE4, 1);

        if this != 0 {
            d_actor_state_dtor(this, 0);
        }

        if destroy > 0 {
            crate::resource::registry::f_base_operator_delete(this as u32);
        }
    }
    this
}

/// Binds the pending model, posts the model-context reset and runs the second
/// per-frame hook.
///
/// This is slot 6 of `0x80309938` (vtable offset `+0x20`).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800626A0`.
/// - Extent: `0x800626A0..0x80062744` (164 bytes, 41 instructions), ending at
///   the `blr` at `0x80062740`; `0x80062750` starts 12 bytes later.
/// - Table: slot 6 of `0x80309938` (word `0x80309958`).
/// - Evidence: `work/wave293/c_dis_run2.txt`.
/// - observed calls: vtable `+0x60` slot `+0xE4` with `this`; when its result
///   is non-zero the body returns `1`. Otherwise, when `+0x3D8` is non-zero,
///   [`da_rot_objs_base_rotation_move_25a0`] runs and its zero result triggers
///   [`d_actor_delete_actor(this, 1)`](d_actor_delete_actor) and an immediate `1` return. The
///   remaining path calls interface `+0x394` slot `+0x10` with receiver
///   `this+0x394`, then vtable slot `+0xE8` with `this`, and returns `1`.
/// - observed stores: none outside the 16-byte frame. The interface call takes
///   no argument; the original leaves `r4` untouched, so `0` is passed.
///
/// # Arguments
/// - `this`: actor; `+0x60` is the class vtable, `+0x3D8` the model handle,
///   `+0x394` the model-context interface.
///
/// # Returns
/// Always `1` on the normal path; the early gate also returns `1`.
///
/// # Safety
/// `+0x60` and `+0x394` must hold live vtables that provide slots `+0xE4`,
/// `+0xE8` and `+0x10`.
///
/// # Confidence
/// high - every slot, guard and call is literal; the interface slot's unused
/// argument is `// inferred:` from the untouched `r4`.
pub unsafe fn execute_hooks_and_delete_on_rot_move_fail_800626a0(this: usize) -> u32 {
    if call_actor_slot1(this, 0xE4) != 0 {
        return 1;
    }

    if PlUnk80062600::at(this).unk_3d8() != 0 {
        if da_rot_objs_base_rotation_move_25a0(this) == 0 {
            d_actor_delete_actor(this, 1);
            return 1;
        }
    }

    let _ = call_interface_slot(this + 0x394, 0x10, 0);
    let _ = call_actor_slot1(this, 0xE8);
    1
}

/// Reports whether the actor may step and currently holds a model.
///
/// This is slot 10 of `0x80309938` (vtable offset `+0x30`).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80062750`.
/// - Extent: `0x80062750..0x8006279C` (76 bytes, 19 instructions), ending at
///   the `blr` at `0x80062798`.
/// - Table: slot 10 of `0x80309938` (word `0x80309968`).
/// - Evidence: `work/wave293/c_dis_run2.txt`.
/// - observed calls: [`d_actor_pre_draw_80064540`]; a zero result returns `0` immediately.
/// - observed: the answer is `lwz r3,0x3D8(this)` / `neg r0,r3` /
///   `or r0,r0,r3` / `rlwinm r3,r0,1,31,31`, i.e. `+0x3D8 != 0`.
/// - observed stores: none.
///
/// # Arguments
/// - `this`: actor; `+0x3D8` is the model handle.
///
/// # Returns
/// `0` when [`d_actor_pre_draw_80064540`] refuses, otherwise `1` when `+0x3D8` is non-zero.
///
/// # Safety
/// `this` must be a live actor accepted by [`d_actor_pre_draw_80064540`].
///
/// # Confidence
/// high - the predicate call and the non-zero idiom are literal.
pub unsafe fn check_pre_draw_and_model_3d8_80062750(this: usize) -> u32 {
    if d_actor_pre_draw_80064540(this) == 0 {
        return 0;
    }
    u32::from(PlUnk80062600::at(this).unk_3d8() != 0)
}

/// Walks the `0xE4`-stride layer range and refreshes each layer.
///
/// This is slot 3 of `0x80309938` (vtable offset `+0x14`).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800627A0`.
/// - Extent: `0x800627A0..0x800627F8` (88 bytes, 22 instructions), ending at
///   the `blr` at `0x800627F4`.
/// - Table: slot 3 of `0x80309938` (word `0x8030994C`).
/// - Evidence: `work/wave293/c_dis_run2.txt`.
/// - observed calls: `0x8007F950(layer)` once per record.
/// - observed stores: none outside the 16-byte frame.
/// - observed: the guard is `lwz r0,0x3D8(this)`; the start/end are
///   `+0x3DC`/`+0x3E0`; the loop is `bl 0x8007F950`; `addi r31,r31,0xE4`;
///   `cmplw r31,r30`; `bc 12,0` (`blt`) back to the call, i.e. a do-while, not
///   a pre-tested loop.
///
/// # Arguments
/// - `this`: actor; `+0x3D8` is the layer-range present word, `+0x3DC` the
///   first record and `+0x3E0` the one-past-end record.
///
/// # Returns
/// Always `1`.
///
/// # Safety
/// `+0x3DC..+0x3E0` must delimit readable `0xE4`-byte records with a live
/// `+0xDC` byte for [`crate::game::stage::d_bg_ctr_release`].
///
/// # Confidence
/// high - the stride, bounds and post-tested loop are literal.
pub unsafe fn release_bg_ctr_array_800627a0(this: usize) -> u32 {
    if PlUnk80062600::at(this).unk_3d8() != 0 {
        let mut layer = PlUnk80062600::at(this).unk_3dc() as usize;
        let end = PlUnk80062600::at(this).unk_3e0() as usize;
        loop {
            crate::game::stage::d_bg_ctr_release(layer);
            layer += 0xE4;
            if layer >= end {
                break;
            }
        }
    }
    1
}

// Functions moved to one file per class (docs/LAYOUT.md), re-exported so
// their old paths keep working.
#[allow(unused_imports)]
mod moved {}
#[allow(unused_imports)]
pub use crate::actors::base::actor::*;
#[allow(unused_imports)]
pub use crate::actors::base::actor_create_manager::*;
#[allow(unused_imports)]
pub use crate::actors::base::actor_group_id_manager::*;
#[allow(unused_imports)]
pub use crate::actors::base::actor_manager::*;
#[allow(unused_imports)]
pub use crate::actors::base::actor_multi_state::*;
#[allow(unused_imports)]
pub use crate::actors::base::actor_state::*;
#[allow(unused_imports)]
pub use crate::actors::base::base_actor::*;
#[allow(unused_imports)]
pub use crate::actors::base::d_base::*;
#[allow(unused_imports)]
pub use crate::actors::base::stage_actor::*;
#[allow(unused_imports)]
pub use crate::audio::audio::*;
#[allow(unused_imports)]
pub use crate::enemies::spiny_base::*;
#[allow(unused_imports)]
pub use crate::framework::heap_allocator::*;
#[allow(unused_imports)]
pub use crate::framework::nw4r::*;
#[allow(unused_imports)]
pub use crate::game_data::cd::*;
#[allow(unused_imports)]
pub use crate::menus::character_change_select_base::*;
#[allow(unused_imports)]
pub use crate::objects::blocks::da_rot_block::*;
#[allow(unused_imports)]
pub use crate::objects::fire_ball_base::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::ice_ashiba_base::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_down_on_base::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_main::*;
#[allow(unused_imports)]
pub use crate::objects::lifts::lift_remocon_main::*;
#[allow(unused_imports)]
pub use crate::objects::net_enemy::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::move_pipe::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::obj_pipe_base::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::sink_dokan::*;
#[allow(unused_imports)]
pub use crate::objects::pipes::zoom_pipe_base::*;
#[allow(unused_imports)]
pub use crate::player::ac_py_hio_speed::*;
#[allow(unused_imports)]
pub use crate::player::ac_py_key::*;
#[allow(unused_imports)]
pub use crate::player::player_base::*;
#[allow(unused_imports)]
pub use crate::player::py_anm_hio::*;
#[allow(unused_imports)]
pub use crate::player::py_anm_main_hio::*;
#[allow(unused_imports)]
pub use crate::player::py_demo_mng::*;
#[allow(unused_imports)]
pub use crate::player::py_mdl_base_hio::*;
#[allow(unused_imports)]
pub use crate::player::py_mng::*;
#[allow(unused_imports)]
pub use crate::player::py_model_hio::*;
#[allow(unused_imports)]
pub use crate::player::yoshi::yoshi_model_hio::*;
#[allow(unused_imports)]
pub use crate::scenes::sc_stage::*;
#[allow(unused_imports)]
pub use crate::stage::attention::*;
#[allow(unused_imports)]
pub use crate::stage::balloon_mng::*;
#[allow(unused_imports)]
pub use crate::stage::bc::*;
#[allow(unused_imports)]
pub use crate::stage::circle_light_mask::*;
#[allow(unused_imports)]
pub use crate::stage::ef::*;
#[allow(unused_imports)]
pub use crate::stage::light_base::*;
#[allow(unused_imports)]
pub use crate::stage::obj_spin_child_base::*;
#[allow(unused_imports)]
pub use crate::stage::rot_objs_base::*;
#[allow(unused_imports)]
pub use crate::stage::spin_child_base::*;
