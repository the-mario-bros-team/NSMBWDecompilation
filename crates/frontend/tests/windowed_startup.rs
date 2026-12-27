use std::{
    env, fs,
    process::Command,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

// NSMBW_TEST_GAME points to a local extracted disc. Run on a graphical
// session with Vulkan support, or choose another backend with NSMBW_TEST_RENDERER.
#[test]
#[ignore = "requires an extracted disc and a display"]
fn startup_overlay_presents_frames() {
    let game = fs::canonicalize(env::var_os("NSMBW_TEST_GAME").expect("set NSMBW_TEST_GAME"))
        .expect("resolve the extracted disc directory");
    let renderer = env::var("NSMBW_TEST_RENDERER").unwrap_or_else(|_| "vulkan".into());
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let work = env::temp_dir().join(format!("nsmbw-windowed-startup-{unique}"));
    fs::create_dir(&work).unwrap();
    let stdout = work.join("stdout.log");
    let stderr = work.join("stderr.log");
    let mut child = Command::new(env!("CARGO_BIN_EXE_nsmbw-port"))
        .current_dir(&work)
        .arg("--game")
        .arg(game)
        .args([
            "--renderer",
            &renderer,
            "--frames",
            "8",
            "--fps",
            "60",
            "--interpreter",
            "--unpaced",
            "--no-audio",
        ])
        .env("RUST_BACKTRACE", "1")
        .stdout(fs::File::create(&stdout).unwrap())
        .stderr(fs::File::create(&stderr).unwrap())
        .spawn()
        .expect("launch the windowed port");

    let deadline = Instant::now() + Duration::from_secs(60);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break Some(status);
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            child.wait().unwrap();
            break None;
        }
        thread::sleep(Duration::from_millis(50));
    };
    let output = fs::read_to_string(stdout).unwrap();
    let errors = fs::read_to_string(stderr).unwrap();
    let presented = output.lines().find_map(|line| {
        let (_, result) = line.split_once(" game frames, ")?;
        let (count, _) = result.split_once(" presented; validation errors: 0")?;
        count.parse::<u64>().ok()
    });
    assert!(
        status.is_some_and(|status| status.success()) && presented.is_some_and(|count| count > 0),
        "startup failed with {renderer} ({status:?}); logs at {}\n{output}\n{errors}",
        work.display()
    );
    fs::remove_dir_all(work).unwrap();
}
