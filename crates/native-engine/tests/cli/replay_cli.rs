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
    fs::write(&script, "b i .\n").unwrap();
    assert_eq!(
        demo("20", &["--multiplayer", "2", "--inputs", "bi."]),
        demo("20", &["--multiplayer", "2", "--script", path(&script)])
    );
}
