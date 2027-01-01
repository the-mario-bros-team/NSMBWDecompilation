//! Starting the game, and the few things asked of Windows directly: is
//! Shift (or a controller's Back) held, and opening a web page.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use crate::store::Store;
use crate::versions::Version;

/// The game's console output goes here, in the version's folder.
pub const LOG: &str = "nsmbw-port.log";

/// Keeps a console program from opening a console window of its own.
pub fn no_console(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = command;
}

/// Why `version` cannot be started right now, in words for the player.
pub fn problem(store: &Store, version: &Version, versions: &[Version]) -> Option<String> {
    game_paths(store, version, versions).err()
}

fn game_paths(
    store: &Store,
    version: &Version,
    versions: &[Version],
) -> Result<(PathBuf, crate::disc::Found), String> {
    if !version.playable {
        return Err(if version.status.is_empty() {
            format!("The port cannot run {} yet.", version.title)
        } else {
            version.status.clone()
        });
    }
    let Some(game) = store.try_game_dir(version)? else {
        return Err(format!("No game folder is set for {}.", version.title));
    };
    if !game.exists() {
        return Err(format!(
            "The game folder is not there any more: {}",
            game.display()
        ));
    }
    let disc = crate::disc::identify(&game)?;
    crate::disc::judge(&disc, version, versions)?;
    if !crate::cpu::has_v2() {
        return Err("This processor is too old for the port: it needs SSE4.2 and POPCNT (Intel Nehalem, AMD Bulldozer or newer).".into());
    }
    let exe = store.game_exe();
    if !exe.is_file() {
        return Err(format!("The game program is missing: {}", exe.display()));
    }
    Ok((exe, disc))
}

/// Starts the game for `version`: `nsmbw-port --game <folder>` with the
/// version's folder as its working folder, so its settings and saves are its
/// own. The game's output goes to [`LOG`] there.
pub fn start(
    store: &Store,
    version: &Version,
    versions: &[Version],
    input_args: &[String],
) -> Result<Child, String> {
    let (exe, disc) = game_paths(store, version, versions)?;
    let dir = store.version_dir(version);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut command = frontend_command(&exe, &disc.root, &dir, store.options(version), input_args);
    // The tested direct SDK and native audio path is specific to USA revision 1.
    if disc.id == "SMNE01"
        && disc.revision == 1
        && version.id == "nsmbw"
        && store.options(version).is_empty()
    {
        command
            .env("NSMBW_DIRECT_SDK", "1")
            .env("NSMBW_RUST_BODIES", "direct")
            .env("NSMBW_RUST_BODIES_NEST", "1")
            .env("NSMBW_RUST_BODIES_ALL", "1")
            .env("NSMBW_RUST_BODIES_FP_LEAVES", "1")
            .env("NSMBW_RUST_MEMCPY", "1")
            .args([
                "--interpreter",
                "--native-ax-pcm16",
                "--native-ax-pcm8",
                "--native-ax-adpcm",
                "--native-ax-direct-src2",
                "--native-ax-fixed-src1",
                "--native-ax-cubic-src",
            ]);
    }
    match std::fs::File::create(dir.join(LOG)).and_then(|f| Ok((f.try_clone()?, f))) {
        Ok((out, err)) => {
            command.stdout(out).stderr(err);
        }
        Err(_) => {
            command.stdout(Stdio::null()).stderr(Stdio::null());
        }
    }
    no_console(&mut command);
    command.spawn().map_err(|e| format!("{} could not be started: {e}", exe.display()))
}

pub(crate) fn frontend_command(
    exe: &Path,
    game: &Path,
    dir: &Path,
    options: &[String],
    input_args: &[String],
) -> Command {
    let mut command = Command::new(exe);
    command
        .arg("--game")
        .arg(game)
        .args(options)
        .args(input_args)
        .current_dir(dir)
        .stdin(Stdio::null());
    command
}

/// The last lines the game wrote before it stopped, for an error message.
pub fn log_tail(dir: &Path) -> String {
    let log = std::fs::read(dir.join(LOG)).unwrap_or_default();
    summarize_log(&log)
}

fn summarize_log(log: &[u8]) -> String {
    let text = String::from_utf8_lossy(log);
    let mut lines: Vec<_> = text.lines().rev().filter(|line| !line.trim().is_empty()).take(4).collect();
    lines.reverse();
    let tail = lines.join("\n");
    match tail.char_indices().rev().nth(599) {
        Some((start, _)) if start > 0 => format!("...{}", &tail[start..]),
        _ => tail,
    }
}

#[test]
fn log_tail_keeps_the_fatal_error_after_a_long_line() {
    let text = format!("boot\n{}\nfatal: device lost\n", "timing data ".repeat(100));
    let tail = summarize_log(text.as_bytes());
    assert!(tail.starts_with("..."));
    assert!(tail.ends_with("fatal: device lost"));
    assert_eq!(tail.chars().count(), 603);
}

#[test]
fn log_tail_recovers_after_invalid_utf8() {
    let log = b"old\nboot\n\ninvalid: \xff\nrender\nfatal: device lost\n";
    assert_eq!(summarize_log(log), "boot\ninvalid: \u{fffd}\nrender\nfatal: device lost");
}

/// Is a Shift key down right now.
pub fn shift_held() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_SHIFT};
        // SAFETY: a plain query of the keyboard's state.
        unsafe { GetAsyncKeyState(i32::from(VK_SHIFT)) as u16 & 0x8000 != 0 }
    }
    #[cfg(not(windows))]
    false
}

/// Is Back (View) held on any Xbox-style controller right now.
pub fn pad_back_held() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::Input::XboxController::{XInputGetState, XINPUT_GAMEPAD_BACK, XINPUT_STATE};
        (0..4).any(|i| {
            let mut state: XINPUT_STATE = unsafe { std::mem::zeroed() };
            // SAFETY: `state` is a valid XINPUT_STATE to fill in.
            unsafe { XInputGetState(i, &mut state) == 0 && state.Gamepad.wButtons & XINPUT_GAMEPAD_BACK != 0 }
        })
    }
    #[cfg(not(windows))]
    false
}

/// Opens a web page in the player's browser. Only web addresses
/// (`port_update::is_web_url`) are handed to Windows.
pub fn open_url(url: &str) -> bool {
    if !port_update::is_web_url(url) {
        return false;
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() };
        // SAFETY: both strings are NUL-terminated and outlive the call.
        let r = unsafe { ShellExecuteW(std::ptr::null_mut(), wide("open").as_ptr(), wide(url).as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
        r as usize > 32
    }
    #[cfg(not(windows))]
    false
}

/// Hands the launcher's memory back to Windows until it is touched again:
/// called when another window comes to the front, so that a launcher left
/// open behind other things costs them next to nothing.
pub fn trim_memory() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::ProcessStatus::K32EmptyWorkingSet;
        use windows_sys::Win32::System::Threading::GetCurrentProcess;
        // SAFETY: asks Windows to page this process's memory out; nothing
        // is freed, and it comes back as it is used.
        unsafe { K32EmptyWorkingSet(GetCurrentProcess()) };
    }
}

/// Opens a folder in Explorer.
pub fn open_folder(dir: &Path) {
    let opener = if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    let _ = Command::new(opener).arg(dir).spawn();
}
