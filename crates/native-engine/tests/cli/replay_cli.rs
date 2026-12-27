use super::*;
use game_files::{
    save::{CourseFlags, Save},
    tileset::TILES,
};

#[path = "../support/archive_fixture.rs"]
mod archive_fixture;
use archive_fixture::{pack, placements, stage_bytes};

fn authored(scratch: &Scratch) -> (PathBuf, PathBuf) {
    let arc = scratch.path("authored.arc");
    let tiles = scratch.path("authored-tiles.arc");
    let members = [
        ("course1.bin", stage_bytes()),
        ("course1_bgdatL0.bin", placements(&[[0, 4, 5, 1, 1]])),
        ("course1_bgdatL1.bin", placements(&[[0, 0, 0, 25, 1]])),
        ("course1_bgdatL2.bin", placements(&[[0, 0, 3, 5, 1]])),
    ];
    fs::write(&arc, pack(&[("course", &members)])).unwrap();
    let mut table = vec![0; TILES * 8];
    table[..4].copy_from_slice(&1u32.to_be_bytes());
    fs::write(
        &tiles,
        pack(&[
            ("BG_chk", &[("d_bgchk_fixture.bin", table)]),
            (
                "BG_unt",
                &[
                    ("fixture_hd.bin", vec![0, 0, 1, 1]),
                    ("fixture.bin", vec![3, 0, 0, 0xfe, 0xff]),
                ],
            ),
        ]),
    )
    .unwrap();
    (arc, tiles)
}

fn archive(arc: &Path, tiles: &Path, more: &[&str]) -> Vec<String> {
    let mut args = [
        "--course-archive",
        path(arc),
        "--tileset",
        "0",
        path(tiles),
        "--goal",
        "144,0,20,160",
        "--ticks",
        "90",
    ]
    .map(String::from)
    .to_vec();
    args.extend(more.iter().copied().map(String::from));
    args
}

fn run_owned(args: &[String]) -> Output {
    run(&args.iter().map(String::as_str).collect::<Vec<_>>())
}

#[test]
fn script_file_replays_identically_to_compact_cli_input() {
    let tmp = Scratch::new();
    let script = tmp.path("pattern.txt");
    fs::write(&script, "# first jump\nR r*19\n").unwrap();
    assert_eq!(
        demo("20", &["--script", path(&script)]),
        demo("20", &["--inputs", "Rrrrrrrrrrrrrrrrrrrr"])
    );
}

#[test]
fn rejects_using_inline_and_file_controls_together() {
    rejection(
        &[
            "--headless-demo",
            "--ticks",
            "1",
            "--inputs",
            ".",
            "--script",
            "unused",
        ],
        "choose --inputs or --script",
    );
}

#[test]
fn invalid_script_does_not_create_output_files() {
    let tmp = Scratch::new();
    let script = tmp.path("bad.txt");
    let image = tmp.path("frame.png");
    fs::write(&script, "r*10\nL*0").unwrap();
    rejection(
        &[
            "--headless-demo",
            "--ticks",
            "1",
            "--script",
            path(&script),
            "--out-png",
            path(&image),
        ],
        "line 2",
    );
    assert!(!image.exists());
}

#[test]
fn archive_mode_requires_an_explicit_goal() {
    rejection(
        &["--course-archive", "unused.arc", "--ticks", "1"],
        "requires --goal",
    );
}

#[test]
fn rejects_nonfinite_or_degenerate_goal_regions() {
    for goal in [
        "nan,0,1,1",
        "0,0,inf,1",
        "0,0,0,1",
        "0,0,-1,1",
        "1,1,2",
        "1e30,1,1,1",
    ] {
        rejection(
            &[
                "--course-archive",
                "unused.arc",
                "--goal",
                goal,
                "--ticks",
                "1",
            ],
            "finite",
        );
    }
}

#[test]
fn validates_archive_slot_arguments() {
    rejection(
        &[
            "--course-archive",
            "unused.arc",
            "--tileset",
            "4",
            "tiles.arc",
        ],
        "0 through 3",
    );
    rejection(
        &["--course-archive", "unused.arc", "--course-file", "5"],
        "1 through 4",
    );
    rejection(
        &["--course-archive", "unused.arc", "--entrance", "256"],
        "0 through 255",
    );
}

#[test]
fn archive_only_options_are_rejected_in_demo_mode() {
    rejection(
        &["--headless-demo", "--ticks", "1", "--save-in", "unused.sav"],
        "require --course-archive",
    );
}

#[test]
fn loads_authored_tiles_and_clears_the_registered_archived_course() {
    let tmp = Scratch::new();
    let (arc, tiles) = authored(&tmp);
    let summary = stdout(run_owned(&archive(&arc, &tiles, &[])));
    assert_eq!(field(&summary, "mode"), "course-archive");
    assert_eq!(field(&summary, "screen"), "CourseClear");
    assert_eq!(field(&summary, "pcm_frames"), "72000");
}

#[test]
fn missing_collision_tileset_is_reported_during_archive_loading() {
    let tmp = Scratch::new();
    let (arc, _) = authored(&tmp);
    rejection(
        &[
            "--course-archive",
            path(&arc),
            "--goal",
            "144,0,20,160",
            "--ticks",
            "20",
        ],
        "unavailable tile object",
    );
}

#[test]
fn invalid_tileset_archive_is_rejected() {
    let tmp = Scratch::new();
    let (arc, tiles) = authored(&tmp);
    fs::write(&tiles, pack(&[("BG_unt", &[("wrong.bin", Vec::new())])])).unwrap();
    let args = archive(&arc, &tiles, &[]);
    rejection(
        &args.iter().map(String::as_str).collect::<Vec<_>>(),
        "missing tileset member",
    );
}

#[test]
fn alternate_entrance_is_resolved_in_its_own_zone() {
    let tmp = Scratch::new();
    let (arc, tiles) = authored(&tmp);
    let initial = stdout(run_owned(&archive(&arc, &tiles, &["--inputs", ""])));
    let alternate = stdout(run_owned(&archive(
        &arc,
        &tiles,
        &["--inputs", "", "--entrance", "2"],
    )));
    assert_ne!(
        field(&initial, "state_digest"),
        field(&alternate, "state_digest")
    );
    assert_ne!(
        field(&initial, "pixel_digest"),
        field(&alternate, "pixel_digest")
    );
}

#[test]
fn archive_exports_png_wav_and_save_that_can_be_reloaded() {
    let tmp = Scratch::new();
    let (arc, tiles) = authored(&tmp);
    let image = tmp.path("course.png");
    let audio = tmp.path("course.wav");
    let save = tmp.path("course.sav");
    let args = archive(
        &arc,
        &tiles,
        &[
            "--out-png",
            path(&image),
            "--out-wav",
            path(&audio),
            "--out-save",
            path(&save),
        ],
    );
    let report = stdout(run_owned(&args));
    let png = fs::read(image).unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    assert_eq!(&png[12..16], b"IHDR");
    assert_eq!(&png[37..41], b"IDAT");
    let wave = fs::read(audio).unwrap();
    assert_eq!(&wave[8..12], b"WAVE");
    assert!(wave[44..].iter().any(|&b| b != 0));
    let parsed = Save::parse(&fs::read(&save).unwrap()).unwrap();
    assert_ne!(
        parsed.regular[0].courses[0][0].0 & CourseFlags::NORMAL_EXIT,
        0
    );
    let reload = stdout(run_owned(&archive(
        &arc,
        &tiles,
        &["--save-in", path(&save)],
    )));
    assert_eq!(
        field(&report, "state_digest"),
        field(&reload, "state_digest")
    );
}

#[test]
fn save_and_media_outputs_cannot_share_a_path() {
    rejection(
        &[
            "--campaign-soak",
            "--ticks",
            "1",
            "--out-save",
            "same",
            "--out-wav",
            "same",
        ],
        "different paths",
    );
}

#[test]
fn campaign_clears_five_courses_through_save_reload_and_produces_valid_media() {
    let tmp = Scratch::new();
    let image = tmp.path("soak.png");
    let audio = tmp.path("soak.wav");
    let save = tmp.path("soak.sav");
    let output = stdout(run(&[
        "--campaign-soak",
        "--ticks",
        "400",
        "--out-png",
        path(&image),
        "--out-wav",
        path(&audio),
        "--out-save",
        path(&save),
    ]));
    for (key, value) in [
        ("mode", "campaign-soak"),
        ("cleared_courses", "5"),
        ("reloads", "1"),
        ("screen", "CourseClear"),
        ("pcm_frames", "320000"),
    ] {
        assert_eq!(field(&output, key), value);
    }
    let save = Save::parse(&fs::read(save).unwrap()).unwrap();
    for (world, course) in [(0, 0), (0, 1), (0, 2), (0, 3), (1, 0)] {
        assert_ne!(
            save.regular[0].courses[world][course].0 & CourseFlags::NORMAL_EXIT,
            0
        );
    }
    assert!(save.regular[0].worlds[1].unlocked());
    let png = fs::read(image).unwrap();
    assert_eq!(&png[37..41], b"IDAT");
    let wav = fs::read(audio).unwrap();
    assert_eq!(&wav[..4], b"RIFF");
    assert_eq!(le32(&wav, 40), 400 * 800 * 4);
}

#[test]
fn campaign_input_recording_can_keep_the_player_idle() {
    let tmp = Scratch::new();
    let recording = tmp.path("idle.txt");
    fs::write(&recording, ".*160").unwrap();
    let result = stdout(run(&[
        "--campaign-soak",
        "--ticks",
        "160",
        "--script",
        path(&recording),
    ]));
    assert_eq!(field(&result, "cleared_courses"), "0");
    assert_eq!(field(&result, "screen"), "Stage");
}

#[test]
fn campaign_replays_bit_identically_across_fresh_invocations() {
    let tmp = Scratch::new();
    let recording = tmp.path("route.txt");
    fs::write(
        &recording,
        "# Move through all five original courses\nr*400\n",
    )
    .unwrap();
    let args = [
        "--campaign-soak",
        "--ticks",
        "400",
        "--script",
        path(&recording),
    ];
    let a = stdout(run(&args));
    let b = stdout(run(&args));
    assert_eq!(a, b);
    assert_eq!(field(&a, "cleared_courses"), "5");
    for key in [
        "pixel_digest",
        "pcm_digest",
        "replay_digest",
        "state_digest",
    ] {
        assert!(u64::from_str_radix(field(&a, key), 16).is_ok());
    }
}

#[test]
fn authored_archive_180_tick_cli_exports_are_repeatable() {
    let tmp = Scratch::new();
    let (arc, tiles) = authored(&tmp);
    let script = tmp.path("controls.txt");
    fs::write(&script, ".*12 R r*120\n").unwrap();
    let mut summaries = Vec::new();
    let mut media = Vec::new();
    for (png, wav) in [("a.png", "a.wav"), ("b.png", "b.wav")] {
        let png = tmp.path(png);
        let wav = tmp.path(wav);
        let mut args = archive(&arc, &tiles, &[]);
        let ticks = args.iter().position(|arg| arg == "--ticks").unwrap();
        args[ticks + 1] = "180".into();
        args.extend(
            [
                "--out-png",
                path(&png),
                "--out-wav",
                path(&wav),
                "--script",
                path(&script),
            ]
            .into_iter()
            .map(str::to_owned),
        );
        let output = run_owned(&args);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        summaries.push(output.stdout);
        media.push((fs::read(png).unwrap(), fs::read(wav).unwrap()));
    }
    assert_eq!(summaries[0], summaries[1]);
    assert_eq!(media[0], media[1]);
    assert!(media[0].0.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert_eq!(&media[0].1[8..12], b"WAVE");
    assert!(media[0].1[44..].iter().any(|&byte| byte != 0));
}

#[test]
fn compact_story_actions_match_script_file_controls() {
    let tmp = Scratch::new();
    let script = tmp.path("story-actions.txt");
    fs::write(&script, "b i s c p .\n").unwrap();
    assert_eq!(
        demo("20", &["--multiplayer", "2", "--inputs", "biscp."]),
        demo("20", &["--multiplayer", "2", "--script", path(&script)])
    );
}

#[test]
fn course_arc_can_explore_authored_archive_without_a_goal() {
    let tmp = Scratch::new();
    let (arc, tiles) = authored(&tmp);
    let output = stdout(run(&[
        "--course-arc",
        path(&arc),
        "--tileset",
        "0",
        path(&tiles),
        "--ticks",
        "30",
        "--inputs",
        "",
    ]));
    assert_eq!(field(&output, "mode"), "course-archive");
    assert_eq!(field(&output, "screen"), "Stage");
    assert_eq!(field(&output, "gameplay_ticks"), "30");
}

#[test]
fn course_arc_alias_matches_existing_archive_mode_with_a_goal() {
    let tmp = Scratch::new();
    let (arc, tiles) = authored(&tmp);
    let mut args = archive(&arc, &tiles, &[]);
    let legacy = stdout(run_owned(&args));
    args[0] = "--course-arc".into();
    assert_eq!(stdout(run_owned(&args)), legacy);
}

#[test]
fn archive_alias_rejects_an_invalid_u8_file() {
    let tmp = Scratch::new();
    let file = tmp.path("invalid.arc");
    fs::write(&file, b"broken archive").unwrap();
    let output = run(&["--course-arc", path(&file), "--ticks", "10"]);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}

#[test]
fn replay_infers_tick_count_and_party_size_from_recording() {
    let tmp = Scratch::new();
    let file = tmp.path("party.nirp");
    let recorded = demo(
        "70",
        &[
            "--record-replay",
            path(&file),
            "--multiplayer",
            "3",
            "--inputs",
            "Rrrj",
        ],
    );
    let replay = stdout(run(&["--play-replay", path(&file)]));
    assert_eq!(field(&replay, "ticks"), "70");
    assert_eq!(field(&replay, "players"), "3");
    assert_eq!(recorded, replay);
}

#[test]
fn independently_controlled_four_player_replay_verifies() {
    use native_runtime::{party_replay::PartyReplay, Input};
    let tmp = Scratch::new();
    let file = tmp.path("independent.nirp");
    let mut tape = PartyReplay::new(4).unwrap();
    for i in 0..100 {
        tape.push(&[
            Input {
                right: i > 10,
                ..Input::default()
            },
            Input {
                left: i > 10,
                ..Input::default()
            },
            Input {
                jump: i % 20 == 0,
                ..Input::default()
            },
            Input {
                spin: i % 8 == 0,
                ..Input::default()
            },
        ])
        .unwrap();
    }
    fs::write(&file, tape.to_bytes()).unwrap();
    let output = stdout(run(&["--play-replay", path(&file), "--verify-determinism"]));
    assert_eq!(field(&output, "determinism_verified"), "true");
    assert_eq!(field(&output, "players"), "4");
    assert_ne!(
        field(&output, "state_digest"),
        field(&demo("100", &["--multiplayer", "4"]), "state_digest")
    );
}

#[test]
fn boss_replay_preserves_dynamic_attack_and_exit_controls() {
    let tmp = Scratch::new();
    let file = tmp.path("arena.nirp");
    let first = stdout(run(&[
        "--boss-demo",
        "--ticks",
        "320",
        "--record-replay",
        path(&file),
    ]));
    let second = stdout(run(&["--boss-demo", "--play-replay", path(&file)]));
    assert_eq!(field(&first, "screen"), "CourseClear");
    assert_eq!(first, second);
}

#[test]
fn campaign_replay_matches_across_save_reload() {
    let tmp = Scratch::new();
    let file = tmp.path("campaign.nirp");
    let first = stdout(run(&[
        "--campaign-soak",
        "--ticks",
        "400",
        "--record-replay",
        path(&file),
    ]));
    let second = stdout(run(&["--campaign-soak", "--play-replay", path(&file)]));
    assert_eq!(field(&first, "cleared_courses"), "5");
    assert_eq!(field(&first, "reloads"), "1");
    assert_eq!(first, second);
}

#[test]
fn authored_archive_replay_matches_world_pixels_and_stereo_output() {
    let tmp = Scratch::new();
    let (arc, tiles) = authored(&tmp);
    let replay = tmp.path("archive.nirp");
    let before = tmp.path("before.wav");
    let after = tmp.path("after.wav");
    let recorded = stdout(run_owned(&archive(
        &arc,
        &tiles,
        &["--record-replay", path(&replay), "--out-wav", path(&before)],
    )));
    let played = stdout(run_owned(&archive(
        &arc,
        &tiles,
        &[
            "--play-replay",
            path(&replay),
            "--verify-determinism",
            "--out-wav",
            path(&after),
        ],
    )));
    for key in [
        "pixel_digest",
        "pcm_digest",
        "replay_digest",
        "state_digest",
    ] {
        assert_eq!(field(&recorded, key), field(&played, key));
    }
    assert_eq!(fs::read(before).unwrap(), fs::read(after).unwrap());
}

#[test]
fn summary_json_matches_stdout_and_reports_verification() {
    let tmp = Scratch::new();
    let summary = tmp.path("summary.json");
    let output = demo(
        "12",
        &["--summary-json", path(&summary), "--verify-determinism"],
    );
    assert_eq!(fs::read_to_string(summary).unwrap(), output);
    assert_eq!(field(&output, "determinism_verified"), "true");
}

#[test]
fn summary_does_not_overwrite_an_existing_file() {
    let tmp = Scratch::new();
    let summary = tmp.path("summary.json");
    fs::write(&summary, "keep").unwrap();
    let output = run(&[
        "--headless-demo",
        "--ticks",
        "2",
        "--summary-json",
        path(&summary),
    ]);
    assert!(!output.status.success());
    assert_eq!(fs::read_to_string(summary).unwrap(), "keep");
}

#[test]
fn playback_rejects_conflicting_script_input() {
    rejection(
        &["--play-replay", "test.nirp", "--inputs", "r"],
        "playback cannot be combined",
    );
}

#[test]
fn sealed_replay_rejects_wrong_party_or_wrong_initial_session() {
    let tmp = Scratch::new();
    let replay = tmp.path("wrong.nirp");
    demo(
        "20",
        &["--record-replay", path(&replay), "--multiplayer", "2"],
    );
    rejection(
        &["--play-replay", path(&replay), "--multiplayer", "4"],
        "tick count or party size",
    );
    rejection(
        &["--boss-demo", "--play-replay", path(&replay)],
        "initial state differs",
    );
}

#[test]
fn sealed_replay_detects_changed_frame_digest() {
    let tmp = Scratch::new();
    let replay = tmp.path("changed.nirp");
    demo("20", &["--record-replay", path(&replay)]);
    let mut bytes = fs::read(&replay).unwrap();
    *bytes.last_mut().unwrap() ^= 1;
    fs::write(&replay, bytes).unwrap();
    rejection(&["--play-replay", path(&replay)], "frame digest mismatch");
}

#[test]
fn record_and_summary_require_distinct_paths() {
    let tmp = Scratch::new();
    let file = tmp.path("same");
    rejection(
        &[
            "--headless-demo",
            "--ticks",
            "2",
            "--record-replay",
            path(&file),
            "--summary-json",
            path(&file),
        ],
        "distinct paths",
    );
    assert!(!file.exists());
}

#[test]
fn course_arc_defaults_to_lowest_available_file_when_course_one_is_absent() {
    let tmp = Scratch::new();
    let archive = tmp.path("course-two.arc");
    fs::write(
        &archive,
        pack(&[("course", &[("course2.bin", stage_bytes())])]),
    )
    .unwrap();
    let output = stdout(run(&["--course-arc", path(&archive), "--ticks", "12"]));
    assert_eq!(field(&output, "gameplay_ticks"), "12");
}

fn wide_cli(scratch: &Scratch, origin: (u16, u16)) -> (PathBuf, PathBuf) {
    let (_, tiles) = authored(scratch);
    let arc = scratch.path("wide.arc");
    let members = [
        ("course1.bin", archive_fixture::wide_stage_bytes(origin)),
        (
            "course1_bgdatL1.bin",
            placements(&[[0, origin.0, origin.1, 320, 1]]),
        ),
    ];
    fs::write(&arc, pack(&[("course", &members)])).unwrap();
    (arc, tiles)
}

#[test]
fn archive_runs_180_ticks_over_a_320_by_48_multizone_course() {
    let tmp = Scratch::new();
    let (arc, tiles) = wide_cli(&tmp, (0, 0));
    let out = stdout(run(&[
        "--course-arc",
        path(&arc),
        "--tileset",
        "0",
        path(&tiles),
        "--ticks",
        "180",
        "--verify-determinism",
    ]));
    assert_eq!(field(&out, "gameplay_ticks"), "180");
    assert_eq!(field(&out, "screen"), "Stage");
    assert_eq!(field(&out, "determinism_verified"), "true");
}

#[test]
fn archive_far_origin_exports_deterministic_png_and_wav() {
    let tmp = Scratch::new();
    let (arc, tiles) = wide_cli(&tmp, (3000, 3000));
    let png = tmp.path("wide.png");
    let wav = tmp.path("wide.wav");
    let out = stdout(run(&[
        "--course-arc",
        path(&arc),
        "--tileset",
        "0",
        path(&tiles),
        "--ticks",
        "180",
        "--entrance",
        "2",
        "--verify-determinism",
        "--inputs",
        "............Rrrrrrrrr",
        "--out-png",
        path(&png),
        "--out-wav",
        path(&wav),
    ]));
    assert_eq!(field(&out, "gameplay_ticks"), "180");
    assert_eq!(field(&out, "pcm_frames"), "144000");
    assert_eq!(field(&out, "determinism_verified"), "true");
    let png = fs::read(png).unwrap();
    let wav = fs::read(wav).unwrap();
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert_eq!(&wav[8..12], b"WAVE");
    assert_eq!(wav.len(), 44 + 180 * 800 * 4);
    assert!(wav[44..].iter().any(|&b| b != 0));
}

#[test]
fn far_origin_entrances_select_different_world_frames() {
    let tmp = Scratch::new();
    let (arc, tiles) = wide_cli(&tmp, (3000, 3000));
    let report = |entrance| {
        stdout(run(&[
            "--course-arc",
            path(&arc),
            "--tileset",
            "0",
            path(&tiles),
            "--ticks",
            "180",
            "--entrance",
            entrance,
        ]))
    };
    assert_ne!(
        field(&report("1"), "state_digest"),
        field(&report("2"), "state_digest")
    );
}

#[test]
fn large_archive_recording_plays_back_with_the_same_digests() {
    let tmp = Scratch::new();
    let (arc, tiles) = wide_cli(&tmp, (3000, 3000));
    let tape = tmp.path("wide.nirp");
    let baseline = stdout(run(&[
        "--course-arc",
        path(&arc),
        "--tileset",
        "0",
        path(&tiles),
        "--ticks",
        "180",
        "--entrance",
        "2",
        "--record-replay",
        path(&tape),
    ]));
    let replayed = stdout(run(&[
        "--course-arc",
        path(&arc),
        "--tileset",
        "0",
        path(&tiles),
        "--entrance",
        "2",
        "--play-replay",
        path(&tape),
        "--verify-determinism",
    ]));
    for key in [
        "replay_digest",
        "pixel_digest",
        "pcm_digest",
        "state_digest",
    ] {
        assert_eq!(field(&baseline, key), field(&replayed, key));
    }
}

#[test]
fn oversized_archive_still_rejects_a_nonexistent_entrance() {
    let tmp = Scratch::new();
    let (arc, tiles) = wide_cli(&tmp, (3000, 3000));
    rejection(
        &[
            "--course-arc",
            path(&arc),
            "--tileset",
            "0",
            path(&tiles),
            "--ticks",
            "20",
            "--entrance",
            "99",
        ],
        "entry entrance is missing",
    );
}

#[test]
fn wide_archive_small_manual_goal_matches_legacy_mode() {
    let tmp = Scratch::new();
    let (arc, tiles) = wide_cli(&tmp, (3000, 3000));
    let run_mode = |mode| {
        stdout(run(&[
            mode,
            path(&arc),
            "--tileset",
            "0",
            path(&tiles),
            "--ticks",
            "30",
            "--goal",
            "48070,48000,20,120",
        ]))
    };
    assert_eq!(run_mode("--course-arc"), run_mode("--course-archive"));
}

#[test]
fn smoke_runs_every_original_campaign_milestone() {
    let out = stdout(run(&["--full-suite-smoke"]));
    for (key, value) in [
        ("world_mask", "511"),
        ("star_road_mask", "255"),
        ("profile_rank", "5"),
        ("secret_exits", "6"),
        ("cannon_warps", "6"),
        ("ambushes", "8"),
        ("gift_claimed", "true"),
        ("credits_seen", "true"),
        ("closing_save_preserved", "true"),
        ("screen", "Credits"),
        ("cleared_courses", "86"),
        ("reloads", "1"),
        ("save_slot", "3"),
        ("boss_cleared", "true"),
        ("bubble_rescued", "true"),
        ("spatial_audio", "true"),
        ("determinism_verified", "true"),
    ] {
        assert_eq!(field(&out, key), value, "{key}");
    }
}

#[test]
fn smoke_exports_png_stereo_wav_summary_and_selected_save() {
    let tmp = Scratch::new();
    let png = tmp.path("smoke.png");
    let wav = tmp.path("smoke.wav");
    let json = tmp.path("smoke.json");
    let save = tmp.path("smoke.sav");
    let out = stdout(run(&[
        "--full-suite-smoke",
        "--save-slot",
        "1",
        "--out-png",
        path(&png),
        "--out-wav",
        path(&wav),
        "--summary-json",
        path(&json),
        "--out-save",
        path(&save),
    ]));
    assert_eq!(fs::read_to_string(json).unwrap(), out);
    assert!(fs::read(png).unwrap().starts_with(b"\x89PNG\r\n\x1a\n"));
    let wav = fs::read(wav).unwrap();
    assert_eq!(&wav[..4], b"RIFF");
    assert_eq!(u16::from_le_bytes(wav[22..24].try_into().unwrap()), 2);
    assert!(wav[44..].iter().any(|&byte| byte != 0));
    let decoded = Save::parse(&fs::read(save).unwrap()).unwrap();
    assert_eq!(decoded.header.selected_file, 0);
    assert!(decoded.regular[1].is_empty());
    assert!(decoded.regular[2].is_empty());
    assert_ne!(
        decoded.regular[0].courses[8][7].0 & CourseFlags::NORMAL_EXIT,
        0
    );
}

#[test]
fn full_suite_recording_verifies_with_a_four_player_party_on_reload() {
    let tmp = Scratch::new();
    let tape = tmp.path("smoke.nirp");
    let first = stdout(run(&[
        "--full-suite-smoke",
        "--multiplayer",
        "4",
        "--record-replay",
        path(&tape),
    ]));
    let second = stdout(run(&["--full-suite-smoke", "--play-replay", path(&tape)]));
    assert_eq!(first, second);
    assert_eq!(field(&second, "players"), "4");
}

#[test]
fn full_suite_reports_a_short_budget_as_a_failure() {
    rejection(
        &["--full-suite-smoke", "--ticks", "10"],
        "full suite tick budget exhausted",
    );
}

#[test]
fn full_suite_requires_a_teammate_for_rescue() {
    rejection(
        &["--full-suite-smoke", "--multiplayer", "1"],
        "at least two players",
    );
}

#[test]
fn full_suite_rejects_input_that_would_replace_its_scenario() {
    rejection(
        &["--full-suite-smoke", "--inputs", "rrrr"],
        "built-in controls",
    );
}

#[test]
fn full_suite_rejects_conflicting_execution_modes() {
    rejection(
        &["--full-suite-smoke", "--headless-demo", "--ticks", "20"],
        "specified twice",
    );
}

#[test]
fn help_lists_the_complete_smoke_command() {
    assert!(stdout(run(&["--help"])).contains("--full-suite-smoke"));
}

#[test]
fn actor_census_distinguishes_markers_from_declared_rules() {
    let tmp = Scratch::new();
    let (arc, _) = authored(&tmp);
    let before = stdout(run(&["--audit-course-actors", path(&arc)]));
    assert_eq!(field(&before, "parsed_archives"), "1");
    assert_eq!(field(&before, "actor_instances"), "2");
    assert_eq!(field(&before, "actor_types"), "2");
    assert_eq!(field(&before, "marker_only_instances"), "2");
    assert_eq!(field(&before, "archives_with_all_actor_rules"), "0");
    let rules = tmp.path("profiles.txt");
    fs::write(&rules, "# caller-authored table\n7 pickup\n").unwrap();
    let partial = stdout(run(&[
        "--audit-course-actors",
        path(&arc),
        "--actor-rules",
        path(&rules),
    ]));
    assert_eq!(field(&partial, "behavior_rule_instances"), "1");
    assert_eq!(field(&partial, "archives_with_all_actor_rules"), "0");
    fs::write(&rules, "7 pickup\n8 launch-pad\n").unwrap();
    let complete = stdout(run(&[
        "--audit-course-actors",
        path(&arc),
        "--actor-rules",
        path(&rules),
    ]));
    assert_eq!(field(&complete, "behavior_rule_instances"), "2");
    assert_eq!(field(&complete, "behavior_rule_types"), "2");
    assert_eq!(field(&complete, "archives_with_all_actor_rules"), "1");
}

#[test]
fn actor_census_keeps_unreadable_archives_in_the_denominator() {
    let tmp = Scratch::new();
    let dir = tmp.path("archives");
    fs::create_dir(&dir).unwrap();
    fs::write(
        dir.join("valid.arc"),
        pack(&[("course", &[("course1.bin", stage_bytes())])]),
    )
    .unwrap();
    fs::write(dir.join("broken.ARC"), b"not an archive").unwrap();
    fs::write(dir.join("unrelated.txt"), b"unrelated file").unwrap();
    let report = tmp.path("inventory.json");
    let output = stdout(run(&[
        "--audit-course-actors",
        path(&dir),
        "--summary-json",
        path(&report),
    ]));
    assert_eq!(field(&output, "archives"), "2");
    assert_eq!(field(&output, "unreadable_archives"), "1");
    assert_eq!(field(&output, "archives_with_actors"), "1");
    assert_eq!(fs::read_to_string(report).unwrap(), output);
}

#[test]
fn actor_audit_does_not_accept_simulation_controls() {
    rejection(
        &["--audit-course-actors", "input", "--ticks", "12"],
        "optional rules file",
    );
}

#[test]
fn actor_rule_manifest_rejects_duplicates_and_unknown_behaviors() {
    let tmp = Scratch::new();
    let (arc, _) = authored(&tmp);
    let rules = tmp.path("profiles.txt");
    fs::write(&rules, "7 pickup\n7 patrol\n").unwrap();
    rejection(
        &[
            "--audit-course-actors",
            path(&arc),
            "--actor-rules",
            path(&rules),
        ],
        "line 2",
    );
    fs::write(&rules, "7 unrecognized\n").unwrap();
    rejection(
        &[
            "--audit-course-actors",
            path(&arc),
            "--actor-rules",
            path(&rules),
        ],
        "line 1",
    );
}

#[test]
fn authored_arc_executes_requested_actor_behavior_and_replays_it() {
    let tmp = Scratch::new();
    let (arc, tiles) = authored(&tmp);
    let rules = tmp.path("profiles.txt");
    fs::write(&rules, "7 patrol\n").unwrap();
    let baseline = stdout(run_owned(&archive(&arc, &tiles, &["--inputs", ""])));
    let first = stdout(run_owned(&archive(
        &arc,
        &tiles,
        &[
            "--inputs",
            "",
            "--actor-rules",
            path(&rules),
            "--verify-determinism",
        ],
    )));
    let second = stdout(run_owned(&archive(
        &arc,
        &tiles,
        &[
            "--inputs",
            "",
            "--actor-rules",
            path(&rules),
            "--verify-determinism",
        ],
    )));
    assert_eq!(first, second);
    assert_eq!(field(&first, "determinism_verified"), "true");
    assert_ne!(
        field(&first, "state_digest"),
        field(&baseline, "state_digest")
    );
    assert_ne!(
        field(&first, "replay_digest"),
        field(&baseline, "replay_digest")
    );
}

#[test]
fn actor_census_separates_explicit_profile_aliases_from_behavior_rules() {
    let tmp = Scratch::new();
    let (arc, _) = authored(&tmp);
    let aliases = tmp.path("aliases.tsv");
    let rules = tmp.path("rules.txt");
    fs::write(&aliases, "# only one sprite is mapped\n7 900\n99 500\n").unwrap();
    fs::write(&rules, "8 pickup\n").unwrap();
    let report = stdout(run(&[
        "--audit-course-actors",
        path(&arc),
        "--actor-profiles",
        path(&aliases),
        "--actor-rules",
        path(&rules),
    ]));
    assert_eq!(field(&report, "actor_instances"), "2");
    assert_eq!(field(&report, "profile_alias_instances"), "1");
    assert_eq!(field(&report, "profile_alias_types"), "1");
    assert_eq!(field(&report, "archives_with_all_profile_aliases"), "0");
    assert_eq!(field(&report, "behavior_rule_instances"), "0");
    assert_eq!(field(&report, "marker_only_instances"), "2");
    assert!(report.contains("\"profile_alias\":900,\"has_rule\":false"));
    assert!(report.contains("\"profile_alias\":null,\"has_rule\":false"));
}

#[test]
fn two_authored_sprite_types_can_share_a_profile() {
    let tmp = Scratch::new();
    let (arc, _) = authored(&tmp);
    let aliases = tmp.path("aliases.tsv");
    let rules = tmp.path("rules.txt");
    fs::write(&aliases, "7 900\n8 900\n").unwrap();
    fs::write(&rules, "900 launch-pad\n").unwrap();
    let report = stdout(run(&[
        "--audit-course-actors",
        path(&arc),
        "--actor-profiles",
        path(&aliases),
        "--actor-rules",
        path(&rules),
    ]));
    assert_eq!(field(&report, "profile_alias_instances"), "2");
    assert_eq!(field(&report, "profile_alias_types"), "2");
    assert_eq!(field(&report, "archives_with_all_profile_aliases"), "1");
    assert_eq!(field(&report, "behavior_rule_instances"), "2");
    assert_eq!(field(&report, "behavior_rule_types"), "2");
    assert_eq!(field(&report, "archives_with_all_actor_rules"), "1");
    assert_eq!(report.matches("\"profile_alias\":900").count(), 2);
}

#[test]
fn a_present_but_empty_profile_manifest_uses_strict_aliases() {
    let tmp = Scratch::new();
    let (arc, _) = authored(&tmp);
    let aliases = tmp.path("aliases.tsv");
    let rules = tmp.path("rules.txt");
    fs::write(&aliases, "# no aliases\n").unwrap();
    fs::write(&rules, "7 pickup\n8 patrol\n").unwrap();
    let report = stdout(run(&[
        "--audit-course-actors",
        path(&arc),
        "--actor-profiles",
        path(&aliases),
        "--actor-rules",
        path(&rules),
    ]));
    assert_eq!(field(&report, "profile_alias_instances"), "0");
    assert_eq!(field(&report, "behavior_rule_instances"), "0");
    assert_eq!(field(&report, "marker_only_instances"), "2");
}

#[test]
fn actor_profile_manifest_rejects_duplicate_and_out_of_range_rows() {
    let tmp = Scratch::new();
    let (arc, _) = authored(&tmp);
    let aliases = tmp.path("aliases.tsv");
    let options = [
        "--audit-course-actors",
        path(&arc),
        "--actor-profiles",
        path(&aliases),
    ];
    fs::write(&aliases, "7 900\n7 901\n").unwrap();
    rejection(&options, "invalid actor alias at line 2");
    fs::write(&aliases, "7 65536\n").unwrap();
    rejection(&options, "invalid actor alias at line 1");
    for malformed in ["7 1 ridge extra more\n", "7 1 123\n", "7 1 ridge 456\n"] {
        fs::write(&aliases, malformed).unwrap();
        rejection(&options, "invalid actor alias at line 1");
    }
}

#[test]
fn actor_profile_manifest_requires_archive_or_audit_mode() {
    rejection(
        &[
            "--headless-demo",
            "--ticks",
            "12",
            "--actor-profiles",
            "unused.txt",
        ],
        "actor profiles require an authored archive or actor audit",
    );
}

#[test]
fn archived_profile_aliases_apply_rules_and_preserve_deterministic_playback() {
    let tmp = Scratch::new();
    let (arc, tiles) = authored(&tmp);
    let aliases = tmp.path("aliases.tsv");
    let rules = tmp.path("rules.txt");
    fs::write(&aliases, "7 908\n").unwrap();
    fs::write(&rules, "908 patrol\n").unwrap();
    let before = stdout(run_owned(&archive(
        &arc,
        &tiles,
        &["--inputs", "", "--actor-rules", path(&rules)],
    )));
    let args = archive(
        &arc,
        &tiles,
        &[
            "--inputs",
            "",
            "--actor-profiles",
            path(&aliases),
            "--actor-rules",
            path(&rules),
            "--verify-determinism",
        ],
    );
    let out = stdout(run_owned(&args));
    assert_eq!(out, stdout(run_owned(&args)));
    assert_eq!(field(&out, "determinism_verified"), "true");
    assert_ne!(
        field(&out, "replay_digest"),
        field(&before, "replay_digest")
    );
}

#[test]
fn authored_named_profile_records_and_verifies_replay() {
    let tmp = Scratch::new();
    let (_, tiles) = authored(&tmp);
    let arc = tmp.path("named-exit.arc");
    let mut course = stage_bytes();
    let offset = u32::from_be_bytes(course[56..60].try_into().unwrap()) as usize;
    course[offset + 4..offset + 6].copy_from_slice(&2_u16.to_be_bytes());
    fs::write(
        &arc,
        pack(&[(
            "course",
            &[
                ("course1.bin", course),
                ("course1_bgdatL1.bin", placements(&[[0, 0, 0, 25, 1]])),
            ],
        )]),
    )
    .unwrap();
    let aliases = tmp.path("aliases.tsv");
    let rules = tmp.path("rules.txt");
    let replay = tmp.path("authored.nirp");
    fs::write(&aliases, "7 1001 ridge-exit\n").unwrap();
    fs::write(&rules, "ridge-exit scoring-exit\n").unwrap();
    let report = stdout(run(&[
        "--audit-course-actors",
        path(&arc),
        "--actor-profiles",
        path(&aliases),
        "--actor-rules",
        path(&rules),
    ]));
    assert_eq!(field(&report, "behavior_rule_instances"), "1");
    let run_args = [
        "--course-arc",
        path(&arc),
        "--tileset",
        "0",
        path(&tiles),
        "--ticks",
        "50",
        "--actor-profiles",
        path(&aliases),
        "--actor-rules",
        path(&rules),
    ];
    let record = [
        run_args.as_slice(),
        &[
            "--record-replay",
            path(&replay),
            "--inputs",
            "rrrrrrrrrrrrrrrrrrrrrrrr",
        ],
    ]
    .concat();
    let play = [
        run_args.as_slice(),
        &["--play-replay", path(&replay), "--verify-determinism"],
    ]
    .concat();
    let recorded = stdout(run(&record));
    assert_eq!(field(&recorded, "screen"), "CourseClear");
    let played = stdout(run(&play));
    assert_eq!(field(&played, "determinism_verified"), "true");
    for key in ["pixel_digest", "pcm_digest", "state_digest"] {
        assert_eq!(field(&recorded, key), field(&played, key));
    }
}

#[test]
fn actor_manifests_reject_ambiguous_names_and_duplicate_rules_after_resolution() {
    let tmp = Scratch::new();
    let (arc, _) = authored(&tmp);
    let aliases = tmp.path("aliases.tsv");
    let rules = tmp.path("rules.txt");
    for (manifest, rule, error) in [
        (
            "7 1001 ridge-cache\n8 1002 ridge-cache\n",
            "ridge-cache pickup\n",
            "alias",
        ),
        (
            "7 1001 ridge-cache\n8 1001 grove-cache\n",
            "ridge-cache pickup\n",
            "alias",
        ),
        (
            "7 1001 ridge-cache\n",
            "unknown pickup\n1001 pickup\n",
            "rule",
        ),
        (
            "7 1001 ridge-cache\n",
            "ridge-cache pickup\n1001 pickup\n",
            "rule",
        ),
    ] {
        fs::write(&aliases, manifest).unwrap();
        fs::write(&rules, rule).unwrap();
        let output = run(&[
            "--audit-course-actors",
            path(&arc),
            "--actor-profiles",
            path(&aliases),
            "--actor-rules",
            path(&rules),
        ]);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr)
            .contains(&format!("invalid actor {error} at line")));
    }
}

#[test]
fn actor_census_counts_named_identities_separately_from_behavior_rules() {
    let tmp = Scratch::new();
    let folder = tmp.path("courses");
    fs::create_dir(&folder).unwrap();
    for (file, second_sprite) in [("partial.arc", 8_u16), ("named.arc", 9)] {
        let mut course = stage_bytes();
        let sprites = u32::from_be_bytes(course[56..60].try_into().unwrap()) as usize;
        course[sprites + 16..sprites + 18].copy_from_slice(&second_sprite.to_be_bytes());
        fs::write(
            folder.join(file),
            pack(&[("course", &[("course1.bin", course)])]),
        )
        .unwrap();
    }
    let aliases = tmp.path("identities.tsv");
    fs::write(&aliases, "7 1001 ridge-checkpoint\n8 1002\n9 1001\n").unwrap();
    let args = [
        "--audit-course-actors",
        path(&folder),
        "--actor-profiles",
        path(&aliases),
    ];
    let report = stdout(run(&args));
    assert_eq!(field(&report, "parsed_archives"), "2");
    assert_eq!(field(&report, "archives_with_all_profile_aliases"), "2");
    assert_eq!(field(&report, "profile_name_instances"), "3");
    assert_eq!(field(&report, "profile_name_types"), "2");
    assert_eq!(field(&report, "archives_with_all_profile_names"), "1");
    assert_eq!(field(&report, "behavior_rule_instances"), "0");
    assert_eq!(
        report
            .matches("\"profile_name\":\"ridge-checkpoint\"")
            .count(),
        2
    );
    let rules = tmp.path("rules.txt");
    fs::write(&rules, "ridge-checkpoint checkpoint\n").unwrap();
    let with_rule = stdout(run(
        &[args.as_slice(), &["--actor-rules", path(&rules)]].concat()
    ));
    assert_eq!(field(&with_rule, "profile_name_instances"), "3");
    assert_eq!(field(&with_rule, "behavior_rule_instances"), "3");
    assert_eq!(field(&with_rule, "archives_with_all_actor_rules"), "1");
}

#[test]
fn strict_seeded_replay_exports_identical_png_and_pcm() {
    let tmp = Scratch::new();
    let tape = tmp.path("verified.nirp");
    let png = tmp.path("record.png");
    let wav = tmp.path("record.wav");
    let png_verify = tmp.path("verify.png");
    let wav_verify = tmp.path("verify.wav");
    let recorded = demo(
        "24",
        &[
            "--seed",
            "18446744073709551615",
            "--record-replay",
            path(&tape),
            "--out-png",
            path(&png),
            "--out-wav",
            path(&wav),
        ],
    );
    let verified = stdout(run(&[
        "--verify-replay",
        path(&tape),
        "--out-png",
        path(&png_verify),
        "--out-wav",
        path(&wav_verify),
    ]));
    assert_eq!(field(&verified, "seed"), "18446744073709551615");
    assert_eq!(field(&verified, "determinism_verified"), "true");
    for key in [
        "pixel_digest",
        "pcm_digest",
        "replay_digest",
        "state_digest",
    ] {
        assert_eq!(field(&recorded, key), field(&verified, key));
    }
    assert_eq!(fs::read(png).unwrap(), fs::read(png_verify).unwrap());
    assert_eq!(fs::read(wav).unwrap(), fs::read(wav_verify).unwrap());
}

#[test]
fn verification_rejects_a_seed_that_differs_from_the_tape() {
    let tmp = Scratch::new();
    let tape = tmp.path("seed.nirp");
    demo("8", &["--seed", "41", "--record-replay", path(&tape)]);
    rejection(
        &["--verify-replay", path(&tape), "--seed", "42"],
        "seed differs",
    );
}

#[test]
fn strict_verification_requires_an_aggregate_seal() {
    use native_runtime::{party_replay::PartyReplay, Input};
    let tmp = Scratch::new();
    let tape = tmp.path("unsealed.nirp");
    let mut raw = PartyReplay::new(1).unwrap();
    raw.push(&[Input::default()]).unwrap();
    fs::write(&tape, raw.to_bytes()).unwrap();
    rejection(
        &["--verify-replay", path(&tape)],
        "requires a sealed recording",
    );
    assert_eq!(
        field(&stdout(run(&["--play-replay", path(&tape)])), "ticks"),
        "1"
    );
}

#[test]
fn verification_names_the_first_edited_trace_tick() {
    let tmp = Scratch::new();
    let tape = tmp.path("edited-trace.nirp");
    demo("24", &["--record-replay", path(&tape)]);
    let mut bytes = fs::read(&tape).unwrap();
    let trace_start = bytes.len() - 24 - 24 * 8;
    bytes[trace_start + 11 * 8] ^= 1;
    fs::write(&tape, bytes).unwrap();
    rejection(
        &["--verify-replay", path(&tape)],
        "replay desync at tick 11:",
    );
}

#[test]
fn changing_a_valid_input_record_is_detected_at_the_first_tick() {
    let tmp = Scratch::new();
    let tape = tmp.path("changed-control.nirp");
    demo(
        "18",
        &[
            "--record-replay",
            path(&tape),
            "--inputs",
            "rrrrrrrrrrrrrrrrrr",
        ],
    );
    let mut bytes = fs::read(&tape).unwrap();
    bytes[24] ^= 4;
    fs::write(&tape, bytes).unwrap();
    rejection(
        &["--verify-replay", path(&tape)],
        "replay desync at tick 0:",
    );
}

#[test]
fn four_player_replay_crosses_a_linked_area_in_an_authored_archive() {
    let tmp = Scratch::new();
    let (arc, tiles) = wide_cli(&tmp, (0, 0));
    let links = tmp.path("links.txt");
    let tape = tmp.path("party.nirp");
    fs::write(
        &links,
        "# authored route\n1 pipe 2 54,15,24,45\n2 door 1 2640,15,32,45\n",
    )
    .unwrap();
    let args = [
        "--course-arc",
        path(&arc),
        "--tileset",
        "0",
        path(&tiles),
        "--area-links",
        path(&links),
    ];
    let recorded = stdout(run(&[
        args.as_slice(),
        &[
            "--ticks",
            "36",
            "--multiplayer",
            "4",
            "--inputs",
            "i",
            "--record-replay",
            path(&tape),
        ],
    ]
    .concat()));
    let verified = stdout(run(
        &[args.as_slice(), &["--verify-replay", path(&tape)]].concat()
    ));
    assert_eq!(field(&verified, "area"), "2");
    assert_eq!(field(&verified, "players"), "4");
    for key in [
        "state_digest",
        "replay_digest",
        "pcm_digest",
        "pixel_digest",
    ] {
        assert_eq!(field(&recorded, key), field(&verified, key));
    }
}

#[test]
fn malformed_link_manifest_identifies_its_line() {
    let tmp = Scratch::new();
    let (arc, tiles) = wide_cli(&tmp, (0, 0));
    let links = tmp.path("bad-links.txt");
    fs::write(&links, "# line one\n1 hatch 2 54,15,24,45\n").unwrap();
    rejection(
        &[
            "--course-arc",
            path(&arc),
            "--tileset",
            "0",
            path(&tiles),
            "--area-links",
            path(&links),
            "--ticks",
            "4",
        ],
        "invalid area link at line 2",
    );
}

#[test]
fn archive_links_reject_an_entrance_that_points_to_another_file() {
    let tmp = Scratch::new();
    let (arc, tiles) = wide_cli(&tmp, (0, 0));
    let links = tmp.path("external-links.txt");
    fs::write(&links, "1 pipe 3 54,15,24,45\n").unwrap();
    rejection(
        &[
            "--course-arc",
            path(&arc),
            "--tileset",
            "0",
            path(&tiles),
            "--area-links",
            path(&links),
            "--ticks",
            "4",
        ],
        "requires a local destination entrance",
    );
}

#[test]
fn boss_arena_replay_with_four_players_verifies() {
    let tmp = Scratch::new();
    let tape = tmp.path("arena.nirp");
    let recorded = stdout(run(&[
        "--boss-demo",
        "--ticks",
        "180",
        "--multiplayer",
        "4",
        "--record-replay",
        path(&tape),
    ]));
    let verified = stdout(run(&["--boss-demo", "--verify-replay", path(&tape)]));
    assert_eq!(field(&verified, "players"), "4");
    assert_eq!(field(&verified, "determinism_verified"), "true");
    assert_eq!(
        field(&verified, "replay_digest"),
        field(&recorded, "replay_digest")
    );
}

fn closed_pack(scratch: &Scratch) -> (PathBuf, PathBuf) {
    let (arc, tiles) = authored(scratch);
    let mut bytes = stage_bytes();
    let entrances = be32(&bytes, 6 * 8) as usize;
    bytes[entrances + 49] = 0;
    let members = [
        ("course1.bin", bytes),
        ("course1_bgdatL1.bin", placements(&[[0, 0, 0, 25, 1]])),
    ];
    fs::write(&arc, pack(&[("course", &members)])).unwrap();
    (arc, tiles)
}

#[test]
fn validate_pack_checks_real_authored_tile_import_and_reports_counts() {
    let scratch = Scratch::new();
    let (arc, tiles) = closed_pack(&scratch);
    let report = stdout(run(&[
        "--validate-pack",
        path(&arc),
        "--tileset",
        "0",
        path(&tiles),
    ]));
    assert_eq!(field(&report, "archives"), "1");
    assert_eq!(field(&report, "courses"), "1");
    assert_eq!(field(&report, "zones"), "2");
}

#[test]
fn validate_pack_rejects_dangling_file_entrance() {
    let scratch = Scratch::new();
    let (arc, tiles) = authored(&scratch);
    rejection(
        &[
            "--validate-pack",
            path(&arc),
            "--tileset",
            "0",
            path(&tiles),
        ],
        "entrance points outside",
    );
}

#[test]
fn validate_pack_requires_referenced_tilesets() {
    let scratch = Scratch::new();
    let (arc, _) = closed_pack(&scratch);
    rejection(&["--validate-pack", path(&arc)], "unavailable tile object");
}

#[test]
fn validate_pack_rejects_an_empty_directory() {
    let scratch = Scratch::new();
    rejection(&["--validate-pack", path(&scratch.0)], "no course archives");
}

fn local_extraction(scratch: &Scratch) {
    let (arc, tiles) = closed_pack(scratch);
    fs::create_dir_all(scratch.path("files/Stage")).unwrap();
    fs::create_dir_all(scratch.path("files/Object")).unwrap();
    fs::copy(arc, scratch.path("files/Stage/01-01.arc")).unwrap();
    fs::copy(tiles, scratch.path("files/Object/fixture.arc")).unwrap();
}

#[test]
fn retail_audit_uses_local_tilesets_and_steps_the_course() {
    let tmp = Scratch::new();
    local_extraction(&tmp);
    let report = stdout(run(&["--audit-retail", path(&tmp.0), "--ticks", "3"]));
    assert_eq!(field(&report, "archives"), "1");
    assert_eq!(field(&report, "course_files"), "1");
    assert_eq!(field(&report, "course_files_simulated"), "1");
    assert_eq!(field(&report, "ticks_stepped"), "3");
    assert_eq!(field(&report, "stereo_pcm_frames"), "2400");
    assert_eq!(field(&report, "map_routes"), "null");
}

#[test]
fn retail_audit_distinguishes_parse_failures_from_native_rejections() {
    let tmp = Scratch::new();
    local_extraction(&tmp);
    fs::write(tmp.path("files/Stage/bad.arc"), b"invalid").unwrap();
    fs::remove_file(tmp.path("files/Object/fixture.arc")).unwrap();
    let report = stdout(run(&["--audit-retail", path(&tmp.0)]));
    assert_eq!(field(&report, "unreadable_archives"), "1");
    assert_eq!(field(&report, "course_files_rejected"), "1");
    assert_eq!(field(&report, "ticks_stepped"), "0");
}

#[test]
fn retail_course_exercises_a_user_supplied_archive_with_replay_verification() {
    let tmp = Scratch::new();
    local_extraction(&tmp);
    let png = tmp.path("compat.png");
    let wav = tmp.path("compat.wav");
    let report = stdout(run(&[
        "--play-retail-course",
        path(&tmp.0),
        "01-01",
        "--ticks",
        "12",
        "--verify-determinism",
        "--out-png",
        path(&png),
        "--out-wav",
        path(&wav),
    ]));
    assert_eq!(field(&report, "mode"), "play-retail-course");
    assert_eq!(field(&report, "zones"), "2");
    assert_eq!(field(&report, "determinism_verified"), "true");
    assert!(fs::read(png).unwrap().starts_with(b"\x89PNG"));
    assert!(fs::read(wav).unwrap().starts_with(b"RIFF"));
}

#[test]
fn retail_profile_bindings_count_only_explicit_behavior_rules() {
    let tmp = Scratch::new();
    local_extraction(&tmp);
    let aliases = tmp.path("aliases.txt");
    let rules = tmp.path("rules.txt");
    fs::write(&aliases, "7 800 fixture-pickup\n").unwrap();
    fs::write(&rules, "fixture-pickup pickup\n").unwrap();
    let report = stdout(run(&[
        "--audit-retail",
        path(&tmp.0),
        "--actor-profiles",
        path(&aliases),
        "--actor-rules",
        path(&rules),
    ]));
    assert_eq!(field(&report, "actors"), "2");
    assert_eq!(field(&report, "actors_bound"), "1");
}

#[test]
fn retail_play_rejects_stage_path_traversal_before_import() {
    let tmp = Scratch::new();
    local_extraction(&tmp);
    rejection(
        &["--play-retail-course", path(&tmp.0), "../01-01"],
        "invalid stage archive name",
    );
}

#[test]
fn retail_audit_reports_bad_optional_metadata_and_still_checks_courses() {
    let tmp = Scratch::new();
    local_extraction(&tmp);
    fs::create_dir_all(tmp.path("files/WorldMap")).unwrap();
    fs::write(tmp.path("files/WorldMap/RouteInfo.arc"), b"broken").unwrap();
    let report = stdout(run(&["--audit-retail", path(&tmp.0)]));
    assert_eq!(field(&report, "metadata_errors"), "1");
    assert_eq!(field(&report, "course_files_simulated"), "1");
}

#[test]
fn extraction_audit_previews_secondary_files_at_recorded_inbound_entrances() {
    let tmp = Scratch::new();
    local_extraction(&tmp);
    let mut first = stage_bytes();
    let entrance_at = be32(&first, 6 * 8) as usize;
    first[entrance_at + 49] = 2;
    first[entrance_at + 50] = 2;
    let mut second = stage_bytes();
    let settings_at = be32(&second, 8) as usize;
    second[settings_at + 16] = 99;
    let entry = be32(&second, 6 * 8) as usize;
    second[entry + 29] = 1;
    let path = tmp.path("files/Stage/01-01.arc");
    let data = pack(&[("course", &[("course1.bin", first), ("course2.bin", second)])]);
    fs::write(&path, &data).unwrap();
    let report = stdout(run(&[
        "--audit-retail",
        super::path(&tmp.0),
        "--ticks",
        "2",
    ]));
    assert_eq!(field(&report, "arrival_previews"), "1");
    assert_eq!(field(&report, "archives_simulated"), "1");
    assert_eq!(field(&report, "course_files_simulated"), "2");
    assert_eq!(field(&report, "ticks_stepped"), "4");
    assert!(fs::read(&path).unwrap() == data);
}
