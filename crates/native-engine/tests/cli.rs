#[path = "cli/replay_cli.rs"]
mod replay_cli;

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_native-nsmbw"))
        .args(args)
        .output()
        .unwrap()
}

fn stdout(output: Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    String::from_utf8(output.stdout).unwrap()
}

fn rejection(args: &[&str], expected: &str) {
    let output = run(args);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains(expected));
}

fn field<'a>(json: &'a str, name: &str) -> &'a str {
    let (_, rest) = json.split_once(&format!("\"{name}\":")).unwrap();
    if let Some(rest) = rest.strip_prefix('"') {
        rest.split_once('"').unwrap().0
    } else {
        rest.split([',', '}']).next().unwrap()
    }
}

fn demo(ticks: &str, options: &[&str]) -> String {
    let mut args = vec!["--headless-demo", "--ticks", ticks];
    args.extend_from_slice(options);
    stdout(run(&args))
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let id = COUNT.fetch_add(1, Ordering::Relaxed);
            let root =
                std::env::temp_dir().join(format!("native-nsmbw-test-{}-{id}", std::process::id()));
            match fs::create_dir(&root) {
                Ok(()) => return Self(root),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create test directory: {error}"),
            }
        }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Ok(files) = fs::read_dir(&self.0) {
            for path in files.flatten() {
                let _ = fs::remove_file(path.path());
            }
        }
        let _ = fs::remove_dir(&self.0);
    }
}

fn path(p: &Path) -> &str {
    p.to_str().unwrap()
}
fn le16(data: &[u8], at: usize) -> u16 {
    u16::from_le_bytes(data[at..at + 2].try_into().unwrap())
}
fn le32(data: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(data[at..at + 4].try_into().unwrap())
}
fn be32(data: &[u8], at: usize) -> u32 {
    u32::from_be_bytes(data[at..at + 4].try_into().unwrap())
}

#[test]
fn help_lists_both_modes_and_controls() {
    let output = stdout(run(&["--help"]));
    for word in [
        "--headless-demo",
        "--benchmark-ticks",
        "--out-wav",
        "--inputs",
    ] {
        assert!(output.contains(word));
    }
}

#[test]
fn requires_an_explicit_mode() {
    rejection(&[], "choose");
}

#[test]
fn rejects_unknown_flag() {
    rejection(&["--screenshot"], "unknown option");
}

#[test]
fn rejects_duplicate_demo_mode() {
    rejection(
        &["--headless-demo", "--headless-demo", "--ticks", "1"],
        "specified twice",
    );
}

#[test]
fn rejects_conflicting_modes() {
    rejection(
        &["--headless-demo", "--benchmark-ticks", "2"],
        "specified twice",
    );
}

#[test]
fn requires_demo_tick_count() {
    rejection(&["--headless-demo"], "requires --ticks");
}

#[test]
fn rejects_zero_ticks() {
    rejection(&["--benchmark-ticks", "0"], "positive integer");
}

#[test]
fn rejects_negative_ticks() {
    rejection(&["--headless-demo", "--ticks", "-2"], "positive integer");
}

#[test]
fn rejects_nonnumeric_ticks() {
    rejection(&["--benchmark-ticks", "many"], "positive integer");
}

#[test]
fn rejects_duplicate_tick_option() {
    rejection(
        &["--headless-demo", "--ticks", "1", "--ticks", "2"],
        "specified twice",
    );
}

#[test]
fn rejects_benchmark_export_options() {
    rejection(
        &["--benchmark-ticks", "1", "--out-wav", "unused.wav"],
        "benchmark accepts only",
    );
}

#[test]
fn rejects_unpaired_resolution() {
    rejection(
        &["--headless-demo", "--ticks", "1", "--width", "640"],
        "provide --width and --height together",
    );
}

#[test]
fn rejects_unsupported_resolution() {
    rejection(
        &[
            "--headless-demo",
            "--ticks",
            "1",
            "--width",
            "800",
            "--height",
            "600",
        ],
        "unsupported resolution",
    );
}

#[test]
fn rejects_bad_input_script() {
    rejection(
        &["--headless-demo", "--ticks", "1", "--inputs", "?j"],
        "inputs must use",
    );
}

#[test]
fn rejects_missing_export_path() {
    rejection(
        &["--headless-demo", "--ticks", "1", "--out-png"],
        "needs a value",
    );
}

#[test]
fn rejects_same_file_for_both_formats() {
    rejection(
        &[
            "--headless-demo",
            "--ticks",
            "1",
            "--out-png",
            "same",
            "--out-wav",
            "same",
        ],
        "different paths",
    );
}

#[test]
fn refuses_to_overwrite_existing_output() {
    let tmp = Scratch::new();
    let output = tmp.path("existing.png");
    fs::write(&output, b"keep").unwrap();
    let result = run(&[
        "--headless-demo",
        "--ticks",
        "1",
        "--out-png",
        path(&output),
    ]);
    assert!(!result.status.success());
    assert_eq!(fs::read(output).unwrap(), b"keep");
}

#[test]
fn rejects_riff_size_overflow_before_creating_output() {
    let tmp = Scratch::new();
    let output = tmp.path("huge.wav");
    rejection(
        &[
            "--headless-demo",
            "--ticks",
            "1342178",
            "--out-wav",
            path(&output),
        ],
        "RIFF/WAVE size limit",
    );
    assert!(!output.exists());
}

#[test]
fn reports_expected_fixed_tick_rate_and_digests() {
    let summary = demo("3", &[]);
    for (name, value) in [
        ("mode", "headless-demo"),
        ("ticks", "3"),
        ("gameplay_ticks", "3"),
        ("width", "640"),
        ("height", "360"),
        ("sample_rate", "48000"),
        ("pcm_frames", "2400"),
    ] {
        assert_eq!(field(&summary, name), value);
    }
    for name in ["pixel_digest", "pcm_digest", "state_digest"] {
        assert_eq!(field(&summary, name).len(), 16);
        assert!(u64::from_str_radix(field(&summary, name), 16).is_ok());
    }
}

#[test]
fn repeated_invocations_have_identical_summary() {
    assert_eq!(demo("52", &[]), demo("52", &[]));
}

#[test]
fn default_controls_can_clear_original_course() {
    let finished = demo("140", &[]);
    assert_eq!(field(&finished, "screen"), "CourseClear");
    assert_eq!(field(&finished, "pcm_frames"), "112000");
    assert!(field(&finished, "gameplay_ticks").parse::<u32>().unwrap() < 140);
}

#[test]
fn author_controls_change_simulation_and_audio() {
    let moving = demo("20", &["--inputs", "Rrrrrrrrrrrrrrrrrrrr"]);
    let still = demo("20", &["--inputs", ""]);
    assert_ne!(
        field(&moving, "state_digest"),
        field(&still, "state_digest")
    );
    assert_ne!(field(&moving, "pcm_digest"), field(&still, "pcm_digest"));
    assert_ne!(
        field(&moving, "pixel_digest"),
        field(&still, "pixel_digest")
    );
}

#[test]
fn warm_benchmark_reports_separate_rates_without_scratch_growth() {
    let report = stdout(run(&[
        "--benchmark-ticks",
        "5",
        "--width",
        "854",
        "--height",
        "480",
    ]));
    assert_eq!(field(&report, "mode"), "benchmark");
    assert_eq!(field(&report, "ticks"), "5");
    assert_eq!(field(&report, "width"), "854");
    assert_eq!(field(&report, "raster_scratch_stable"), "true");
    for key in ["ticks_per_sec", "raster_fps", "audio_frames_per_sec"] {
        let value = field(&report, key).parse::<f64>().unwrap();
        assert!(value.is_finite() && value > 0.0);
    }
}

#[test]
fn wav_is_non_silent_16_bit_stereo_and_matches_streamed_digest() {
    let tmp = Scratch::new();
    let wave = tmp.path("original demo.wav");
    let report = demo("9", &["--out-wav", path(&wave)]);
    let data = fs::read(wave).unwrap();
    assert_eq!(&data[..4], b"RIFF");
    assert_eq!(&data[8..16], b"WAVEfmt ");
    assert_eq!(&data[36..40], b"data");
    assert_eq!(le32(&data, 4) as usize, data.len() - 8);
    assert_eq!(le32(&data, 16), 16);
    assert_eq!((le16(&data, 20), le16(&data, 22)), (1, 2));
    assert_eq!((le32(&data, 24), le32(&data, 28)), (48_000, 192_000));
    assert_eq!((le16(&data, 32), le16(&data, 34)), (4, 16));
    assert_eq!(le32(&data, 40), 9 * 800 * 4);
    let samples = &data[44..];
    assert_eq!(samples.len(), 9 * 800 * 4);
    assert!(samples
        .as_chunks::<4>()
        .0
        .iter()
        .any(|frame| frame != &[0; 4]));
    let digest = samples.iter().fold(0xcbf29ce484222325_u64, |value, byte| {
        (value ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    });
    assert_eq!(field(&report, "pcm_digest"), format!("{digest:016x}"));
}

#[test]
fn png_contains_valid_chunk_structure_and_nonblank_pixels() {
    let tmp = Scratch::new();
    let image = tmp.path("original demo.png");
    let report = demo(
        "8",
        &[
            "--out-png",
            path(&image),
            "--width",
            "1280",
            "--height",
            "720",
        ],
    );
    let bytes = fs::read(image).unwrap();
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    assert_eq!(be32(&bytes, 8), 13);
    assert_eq!(&bytes[12..16], b"IHDR");
    assert_eq!((be32(&bytes, 16), be32(&bytes, 20)), (1280, 720));
    assert_eq!(&bytes[24..29], &[8, 6, 0, 0, 0]);
    assert_eq!(&bytes[37..41], b"IDAT");
    let idat_len = be32(&bytes, 33) as usize;
    let mut stored = &bytes[43..41 + idat_len - 4];
    assert_eq!(&bytes[41..43], &[0x78, 0x01]);
    let mut scanlines = Vec::new();
    loop {
        let last = stored[0];
        let length = le16(stored, 1);
        assert_eq!(le16(stored, 3), !length);
        scanlines.extend_from_slice(&stored[5..5 + usize::from(length)]);
        stored = &stored[5 + usize::from(length)..];
        if last == 1 {
            break;
        }
        assert_eq!(last, 0);
    }
    assert!(stored.is_empty());
    assert_eq!(&bytes[bytes.len() - 8..], b"IEND\xaeB\x60\x82");
    let (rows, remainder) = scanlines.as_chunks::<{ 1280 * 4 + 1 }>();
    assert!(remainder.is_empty());
    assert_eq!(rows.len(), 720);
    assert_eq!(rows[0][0], 0);
    assert_ne!(&rows[0][1..5], &rows[400][1..5]);
    let digest = rows
        .iter()
        .flat_map(|row| &row[1..])
        .fold(0xcbf29ce484222325_u64, |value, byte| {
            (value ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
        });
    assert_eq!(field(&report, "pixel_digest"), format!("{digest:016x}"));
}

#[test]
fn can_export_png_and_wav_together_without_altering_replay() {
    let tmp = Scratch::new();
    let image = tmp.path("frame.png");
    let audio = tmp.path("sound.wav");
    let baseline = demo("16", &[]);
    let export = demo(
        "16",
        &["--out-png", path(&image), "--out-wav", path(&audio)],
    );
    assert_eq!(baseline, export);
    assert!(image.is_file() && audio.is_file());
}

#[test]
fn round19_boss_demo_completes_its_original_bridge_encounter() {
    let dir = Scratch::new();
    let wav = dir.path("boss.wav");
    let png = dir.path("boss.png");
    let output = stdout(run(&[
        "--boss-demo",
        "--ticks",
        "320",
        "--out-wav",
        path(&wav),
        "--out-png",
        path(&png),
    ]));
    assert_eq!(field(&output, "mode"), "boss-demo");
    assert_eq!(field(&output, "screen"), "CourseClear");
    assert!(fs::read(&wav).unwrap()[44..].iter().any(|byte| *byte != 0));
    assert_eq!(&fs::read(&png).unwrap()[..8], b"\x89PNG\r\n\x1a\n");
}

#[test]
fn round19_cli_configures_four_players_in_the_requested_slot() {
    let dir = Scratch::new();
    let save = dir.path("slot3.sav");
    let output = demo(
        "180",
        &[
            "--save-slot",
            "3",
            "--multiplayer",
            "4",
            "--out-save",
            path(&save),
        ],
    );
    assert_eq!(field(&output, "players"), "4");
    assert_eq!(field(&output, "save_slot"), "3");
    let slots = game_files::save::Save::parse(&fs::read(&save).unwrap()).unwrap();
    assert_eq!(slots.header.selected_file, 2);
    assert!(slots.regular[0].is_empty() && slots.regular[1].is_empty());
    assert!(!slots.regular[2].is_empty());
}

#[test]
fn round19_cli_rejects_an_invalid_slot_number() {
    rejection(
        &["--boss-demo", "--ticks", "3", "--save-slot", "4"],
        "1 through 3",
    );
}

#[test]
fn round19_cli_rejects_more_than_four_players() {
    rejection(
        &["--headless-demo", "--ticks", "3", "--multiplayer", "5"],
        "1 through 4",
    );
}

#[test]
fn campaign_benchmark_exercises_all_nine_worlds() {
    let report = stdout(run(&["--benchmark-campaign"]));
    assert_eq!(field(&report, "mode"), "benchmark-campaign");
    assert_eq!(field(&report, "world_mask"), "511");
    assert_eq!(field(&report, "profile_rank"), "5");
    assert!(field(&report, "raster_fps").parse::<f64>().unwrap() > 0.0);
    assert!(
        field(&report, "audio_frames_per_sec")
            .parse::<f64>()
            .unwrap()
            > 0.0
    );
}

#[test]
fn campaign_benchmark_rejects_an_incomplete_route() {
    rejection(
        &["--benchmark-campaign", "--ticks", "1"],
        "tick budget exhausted",
    );
}

#[test]
fn campaign_benchmark_does_not_accept_external_replay_controls() {
    rejection(
        &["--benchmark-campaign", "--inputs", "r"],
        "benchmark accepts only",
    );
}

#[test]
fn command_line_exports_a_full_hd_png() {
    let scratch = Scratch::new();
    let image = scratch.0.join("full-hd.png");
    let report = demo(
        "1",
        &[
            "--out-png",
            image.to_str().unwrap(),
            "--width",
            "1920",
            "--height",
            "1080",
        ],
    );
    let data = fs::read(image).unwrap();
    assert_eq!(&data[..8], b"\x89PNG\r\n\x1a\n");
    assert_eq!((be32(&data, 16), be32(&data, 20)), (1920, 1080));
    assert_eq!(field(&report, "height"), "1080");
}

#[test]
fn ppm_screenshot_can_select_an_earlier_frame_without_shortening_wav() {
    let tmp = Scratch::new();
    let screenshot = tmp.path("middle.ppm");
    let baseline = tmp.path("baseline.ppm");
    let wav = tmp.path("capture.wav");
    demo(
        "12",
        &[
            "--out-ppm",
            path(&screenshot),
            "--screenshot-tick",
            "3",
            "--out-wav",
            path(&wav),
        ],
    );
    demo("3", &["--out-ppm", path(&baseline)]);
    let ppm = fs::read(&screenshot).unwrap();
    assert!(ppm.starts_with(b"P6\n640 360\n255\n"));
    assert!(ppm == fs::read(&baseline).unwrap());
    let wav = fs::read(wav).unwrap();
    assert_eq!(&wav[..4], b"RIFF");
    assert_eq!(wav.len(), 44 + 12 * 800 * 4);
}

#[test]
fn screenshot_beyond_the_run_fails_before_creating_artifacts() {
    let tmp = Scratch::new();
    let screenshot = tmp.path("too-late.png");
    rejection(
        &[
            "--headless-demo",
            "--ticks",
            "2",
            "--screenshot-tick",
            "3",
            "--out-png",
            path(&screenshot),
        ],
        "screenshot tick exceeds",
    );
    assert!(!screenshot.exists());
}

#[test]
fn ppm_cannot_share_a_path_with_other_outputs() {
    rejection(
        &[
            "--headless-demo",
            "--ticks",
            "2",
            "--out-png",
            "same",
            "--out-ppm",
            "same",
        ],
        "distinct paths",
    );
}

#[test]
fn ghost_run_exports_split_ticks_and_deterministic_overlays() {
    let tmp = Scratch::new();
    let race = tmp.path("reference.replay");
    demo("30", &["--record-replay", path(&race)]);
    let options = [
        "--ghost-replay",
        path(&race),
        "--sound-captions",
        "--hud-palette",
        "colorblind",
        "--verify-determinism",
    ];
    let result = demo("12", &options);
    assert_eq!(field(&result, "course_ticks"), "12");
    assert_eq!(field(&result, "world_ticks"), "12");
    assert_eq!(field(&result, "determinism_verified"), "true");
    assert_eq!(demo("12", &options), result);
}

#[test]
fn campaign_speedrun_splits_continue_after_loading_the_save() {
    let report = stdout(run(&[
        "--campaign-soak",
        "--ticks",
        "400",
        "--speedrun",
        "--verify-determinism",
    ]));
    assert_eq!(field(&report, "reloads"), "1");
    assert!(field(&report, "course_ticks").parse::<u64>().unwrap() > 0);
    assert!(field(&report, "world_ticks").parse::<u64>().unwrap() > 0);
    assert_eq!(field(&report, "determinism_verified"), "true");
}

#[test]
fn boss_rush_clears_all_nine_worlds_with_frame_exact_verification() {
    let report = stdout(run(&["--boss-rush", "--verify-determinism"]));
    assert_eq!(field(&report, "mode"), "boss-rush");
    assert_eq!(field(&report, "cleared_courses"), "9");
    assert_eq!(field(&report, "determinism_verified"), "true");
}

#[test]
fn short_boss_rush_can_export_its_opening_arena_cue() {
    let scratch = Scratch::new();
    let wav = scratch.path("rush.wav");
    let report = stdout(run(&[
        "--boss-rush",
        "--ticks",
        "14",
        "--out-wav",
        path(&wav),
    ]));
    let data = fs::read(wav).unwrap();
    assert_eq!(field(&report, "cleared_courses"), "0");
    assert_eq!(&data[..4], b"RIFF");
    assert!(data[44..].iter().any(|&byte| byte != 0));
}

#[test]
fn challenge_switches_do_not_silently_change_benchmarks() {
    rejection(
        &["--benchmark-ticks", "4", "--ironman"],
        "challenge modifiers require",
    );
}

const BLUEPRINT_SOURCE: &str = "course 32 16 60\nzone 1 0 0 256 256\nzone 2 256 0 256 256\nentry 1 1 3 2\nentry 2 2 17 2\nstart 1\nlink door 1 2 26 0 64 110\ngoal 420 0 40 140\nmodifiers 2 1 0.5 0.5 80\nactor 2 patrol 18 2\n";

#[test]
fn cli_blueprint_constructs_reloads_and_steps_two_areas() {
    let tmp = Scratch::new();
    let source = tmp.path("authored.txt");
    let out = tmp.path("authored.ncrs");
    fs::write(&source, BLUEPRINT_SOURCE).unwrap();
    let authored = stdout(run(&[
        "--author-course",
        path(&out),
        "--blueprint-source",
        path(&source),
        "--ticks",
        "6",
        "--inputs",
        "irrrrr",
    ]));
    assert_eq!(field(&authored, "zones_visited"), "2");
    assert_eq!(field(&authored, "digest_verified"), "true");
    let loaded = stdout(run(&[
        "--validate-authored-course",
        path(&out),
        "--ticks",
        "6",
        "--inputs",
        "irrrrr",
    ]));
    assert_eq!(
        field(&loaded, "state_digest"),
        field(&authored, "state_digest")
    );
}

#[test]
fn cli_blueprint_accepts_incremental_commands_from_stdin() {
    use std::{io::Write, process::Stdio};
    let tmp = Scratch::new();
    let output = tmp.path("stdin.ncrs");
    let mut child = Command::new(env!("CARGO_BIN_EXE_native-nsmbw"))
        .args(["--author-course", path(&output), "--ticks", "2"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(BLUEPRINT_SOURCE.as_bytes())
        .unwrap();
    let result = stdout(child.wait_with_output().unwrap());
    assert_eq!(field(&result, "actors"), "1");
    assert!(fs::read(&output).unwrap().starts_with(b"NCRS"));
}

#[test]
fn cli_blueprint_does_not_write_after_an_invalid_line() {
    let tmp = Scratch::new();
    let source = tmp.path("broken.txt");
    let output = tmp.path("broken.ncrs");
    fs::write(&source, "course 32 12 90\nactor 7 potato 2 3").unwrap();
    rejection(
        &[
            "--author-course",
            path(&output),
            "--blueprint-source",
            path(&source),
        ],
        "course source line 2: unknown actor behavior",
    );
    assert!(!output.exists());
}

#[test]
fn cli_blueprint_checks_the_binary_payload_before_simulation() {
    let tmp = Scratch::new();
    let forged = tmp.path("forged.ncrs");
    let mut bytes = native_runtime::blueprint::Blueprint::compile(BLUEPRINT_SOURCE)
        .unwrap()
        .to_bytes()
        .unwrap();
    bytes[10] ^= 1;
    fs::write(&forged, bytes).unwrap();
    rejection(
        &["--validate-authored-course", path(&forged)],
        "course image checksum mismatch",
    );
}

#[test]
fn cli_blueprint_does_not_overwrite_existing_outputs() {
    let tmp = Scratch::new();
    let script = tmp.path("course.txt");
    let out = tmp.path("course.ncrs");
    fs::write(&script, BLUEPRINT_SOURCE).unwrap();
    fs::write(&out, b"previous").unwrap();
    let result = run(&[
        "--author-course",
        path(&out),
        "--blueprint-source",
        path(&script),
        "--ticks",
        "2",
    ]);
    assert!(!result.status.success());
    assert_eq!(fs::read(out).unwrap(), b"previous");
}

#[test]
fn press_file_records_and_reproduces_four_seat_inputs() {
    let tmp = Scratch::new();
    let source = tmp.0.join("party.press");
    let replay = tmp.0.join("party.replay");
    fs::write(
        &source,
        "# route\n0:down+2:14 p2:4:up:6 p3:5:down p4:8:shake",
    )
    .unwrap();
    let result = demo(
        "30",
        &[
            "--script",
            source.to_str().unwrap(),
            "--record-replay",
            replay.to_str().unwrap(),
            "--verify-determinism",
        ],
    );
    assert_eq!(field(&result, "players"), "4");
    assert_eq!(field(&result, "determinism_verified"), "true");
    let verified = stdout(run(&[
        "--headless-demo",
        "--verify-replay",
        replay.to_str().unwrap(),
    ]));
    assert_eq!(
        field(&result, "replay_digest"),
        field(&verified, "replay_digest")
    );
}

#[test]
fn press_file_flag_accepts_files_without_special_extension() {
    let tmp = Scratch::new();
    let source = tmp.0.join("macro.txt");
    fs::write(&source, "0:down:8").unwrap();
    let one = demo("15", &["--press-file", source.to_str().unwrap()]);
    let two = demo("15", &["--inputs", "rrrrrrrr"]);
    assert_eq!(field(&one, "replay_digest"), field(&two, "replay_digest"));
}

#[test]
fn press_file_rejects_explicit_party_smaller_than_seat_prefix() {
    let tmp = Scratch::new();
    let source = tmp.0.join("wide.press");
    fs::write(&source, "p3:0:2").unwrap();
    rejection(
        &[
            "--headless-demo",
            "--ticks",
            "4",
            "--press-file",
            source.to_str().unwrap(),
            "--multiplayer",
            "2",
        ],
        "more player seats",
    );
}

#[test]
fn stem_wavs_share_tick_count_and_preserve_master_digest() {
    let tmp = Scratch::new();
    let music = tmp.0.join("music.wav");
    let sfx = tmp.0.join("sfx.wav");
    let mix = tmp.0.join("master.wav");
    let result = demo(
        "12",
        &[
            "--inputs",
            "j",
            "--verify-determinism",
            "--out-wav",
            mix.to_str().unwrap(),
            "--out-music-wav",
            music.to_str().unwrap(),
            "--out-sfx-wav",
            sfx.to_str().unwrap(),
        ],
    );
    let base = demo("12", &["--inputs", "j"]);
    assert_eq!(field(&result, "pcm_digest"), field(&base, "pcm_digest"));
    let paths = [mix, music, sfx];
    let [mix, music, effects] = paths.map(|path| {
        let bytes = fs::read(path).unwrap();
        assert_eq!(&bytes[8..12], b"WAVE");
        assert_eq!(bytes.len(), 44 + 12 * 800 * 4);
        bytes
    });
    assert!(music[44..].iter().all(|byte| *byte == 0));
    assert!(effects[44..].iter().any(|byte| *byte != 0));
    assert_eq!(mix, effects);
}

#[test]
fn stem_export_rejects_reused_destination() {
    rejection(
        &[
            "--headless-demo",
            "--ticks",
            "1",
            "--out-sfx-wav",
            "same.wav",
            "--out-music-wav",
            "same.wav",
        ],
        "distinct paths",
    );
}

#[test]
fn deterministic_osd_changes_pixels_without_changing_audio() {
    let base = demo("10", &[]);
    let debug = demo(
        "10",
        &["--debug-osd", "--menu-motion", "--verify-determinism"],
    );
    assert_eq!(field(&debug, "determinism_verified"), "true");
    assert_ne!(field(&debug, "pixel_digest"), field(&base, "pixel_digest"));
    assert_eq!(field(&debug, "pcm_digest"), field(&base, "pcm_digest"));
}
