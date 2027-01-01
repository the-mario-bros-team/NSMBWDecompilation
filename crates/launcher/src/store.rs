//! What the launcher keeps on disk, all under its own folder (the "root",
//! where `nsmbw-launcher.exe` and `nsmbw-port.exe` are):
//!
//! - `launcher.toml`: the selected version, Skip Launcher, extra game options.
//! - one folder per version (`versions\<id>`, or the version's `data`): the
//!   game runs with it as its working folder, so its `port.toml` (the game
//!   folder), `settings.toml` and `saves\nand` are that version's alone.
//!
//! `port.toml` and `settings.toml` are the game's own files: the launcher
//! writes the game folder into the first and changes single keys of the
//! second, leaving everything else in them as it was.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::versions::Version;

pub const FILE: &str = "launcher.toml";
const DEFAULT_EXE: &str = if cfg!(windows) {
    "nsmbw-port.exe"
} else {
    "nsmbw-port"
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// The selected version's id.
    pub selected: String,
    /// Start the game straight away instead of showing the launcher.
    pub skip_launcher: bool,
    /// The game program, relative to the root; empty = `nsmbw-port.exe`.
    pub game_exe: String,
    /// The standalone executable, or the engine next to the ordinary port.
    pub native_exe: String,
    /// A release found while the launcher was skipped: it shows itself once.
    pub update_pending: String,
    /// The newest release the player has been shown.
    pub update_told: String,
    /// Extra options handed to the game, per version id.
    pub options: BTreeMap<String, Vec<String>>,
}

pub struct Store {
    pub root: PathBuf,
    pub state: State,
}

impl Store {
    pub fn load(root: PathBuf) -> Self {
        let root = std::path::absolute(&root).unwrap_or(root);
        let mut state = State::default();
        if let Some(t) = std::fs::read_to_string(root.join(FILE)).ok().and_then(|s| s.parse::<toml::Table>().ok()) {
            let text = |k: &str| t.get(k).and_then(toml::Value::as_str).unwrap_or("").to_string();
            state.selected = text("selected");
            state.skip_launcher = t.get("skip_launcher").and_then(toml::Value::as_bool).unwrap_or(false);
            state.game_exe = text("game_exe");
            state.native_exe = text("native_exe");
            state.update_pending = text("update_pending");
            state.update_told = text("update_told");
            if let Some(options) = t.get("options").and_then(toml::Value::as_table) {
                for (id, list) in options {
                    let args = list.as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default();
                    state.options.insert(id.clone(), args);
                }
            }
        }
        Self { root, state }
    }

    pub fn save(&self) {
        let s = &self.state;
        let quote = |v: &str| toml::Value::String(v.to_string()).to_string();
        let mut text = format!(
            "# NSMBW port launcher.\n\
             # selected: the version last chosen (see versions.toml for the list).\n\
             selected = {}\n\
             # skip_launcher: start the game straight away. Hold Shift while starting\n\
             # (or Back on an Xbox controller) to see the launcher again.\n\
             skip_launcher = {}\n\
             # game_exe: the game program, when it is not nsmbw-port.exe in this folder.\n\
             game_exe = {}\n\
             # native_exe: defaults to native-nsmbw.exe next to the game program.\n\
             native_exe = {}\n\
             # Kept by the launcher: a release found while it was skipped, and the\n\
             # newest release it has shown.\n\
             update_pending = {}\nupdate_told = {}\n\n\
             # Extra options handed to the game, per version: nsmbw = [\"--fullscreen\"]\n\
             # (nsmbw-port --help lists them).\n\
             [options]\n",
            quote(&s.selected),
            s.skip_launcher,
            quote(&s.game_exe),
            quote(&s.native_exe),
            quote(&s.update_pending),
            quote(&s.update_told)
        );
        for (id, args) in &s.options {
            let list: Vec<String> = args.iter().map(|a| quote(a)).collect();
            text.push_str(&format!("{id} = [{}]\n", list.join(", ")));
        }
        if let Err(e) = std::fs::write(self.root.join(FILE), text) {
            eprintln!("{FILE}: {e}");
        }
    }

    /// The game program: on a processor without AVX2, FMA or BMI2 (or with
    /// `NSMBW_FORCE_COMPAT` set), its compat build in the `compat` folder
    /// next to it (`crate::cpu`).
    pub fn game_exe(&self) -> PathBuf {
        let exe = self.port_exe();
        match (crate::cpu::wants_compat(), exe.parent(), exe.file_name()) {
            (true, Some(dir), Some(file)) => dir.join(crate::cpu::COMPAT_DIR).join(file),
            _ => exe,
        }
    }

    fn port_exe(&self) -> PathBuf {
        let name = if self.state.game_exe.is_empty() { DEFAULT_EXE } else { &self.state.game_exe };
        self.root.join(name)
    }

    pub fn native_exe(&self) -> PathBuf {
        if self.state.native_exe.is_empty() {
            self.port_exe().with_file_name("native-nsmbw.exe")
        } else {
            self.root.join(&self.state.native_exe)
        }
    }

    /// The version's working folder (its settings and saves).
    pub fn version_dir(&self, v: &Version) -> PathBuf {
        match v.data.as_deref() {
            Some(".") | Some("") => self.root.clone(),
            Some(d) => self.root.join(d),
            None => self.root.join("versions").join(&v.id),
        }
    }

    /// The version's game folder, from its `port.toml`.
    pub fn try_game_dir(&self, v: &Version) -> Result<Option<PathBuf>, String> {
        let dir = self.version_dir(v);
        let file = dir.join("port.toml");
        let Some(doc) = read_document(&file)? else {
            return Ok(None);
        };
        let Some(item) = doc.get("game_dir") else {
            return Ok(None);
        };
        let game = item
            .as_str()
            .ok_or_else(|| format!("{}: game_dir must be a string", file.display()))?;
        Ok((!game.is_empty()).then(|| dir.join(game)))
    }

    /// Edits the game folder in the version's `port.toml`. Use `None` to clear it.
    pub fn set_game_dir(&self, v: &Version, game: Option<&Path>) -> Result<(), String> {
        let dir = self.version_dir(v);
        let file = dir.join("port.toml");
        let mut doc = read_document(&file)?.unwrap_or_default();
        if game.is_none() && !doc.contains_key("game_dir") {
            return Ok(());
        }
        let mut value = toml_edit::Value::from(
            game.map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default(),
        );
        if let Some(old) = doc.get("game_dir").and_then(toml_edit::Item::as_value) {
            *value.decor_mut() = old.decor().clone();
        }
        doc["game_dir"] = toml_edit::Item::Value(value);
        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        std::fs::write(&file, doc.to_string()).map_err(|e| format!("{}: {e}", file.display()))
    }

    pub fn options(&self, v: &Version) -> &[String] {
        self.state.options.get(&v.id).map_or(&[], Vec::as_slice)
    }
}

// ------------------------------------------------------------ the game's settings

/// A value of one of the game's settings, as `settings.toml` holds it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    Flag(bool),
    Number(i64),
    Word(&'static str),
}

/// One of the game's settings the launcher shows: a key of `settings.toml`
/// (`crates/frontend/src/settings.rs`) and the values it can take.
pub struct Setting {
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    /// The choices, each with its label; the first one marked `true` is the
    /// game's default.
    pub choices: &'static [(Value, &'static str, bool)],
}

use Value::{Flag, Number, Word};

const ON_OFF: [(Value, &str, bool); 2] = [(Flag(false), "Off", true), (Flag(true), "On", false)];
const PAD_PROFILES: [(Value, &str, bool); 2] = [
    (Flag(false), "Configured", true),
    (Flag(true), "Swap jump/run", false),
];
const PAD_PROFILE_HELP: &str =
    "Use the configured gamepad bindings or swap jump and run for this player.";

pub const SETTINGS: [Setting; 13] = [
    Setting {
        key: "fps",
        label: "Frame rate",
        help: "Show every native field at 60 FPS or every other field at 30 FPS.",
        choices: &[
            (Number(30), "30", false),
            (Number(60), "60 (the game's own)", true),
        ],
    },
    Setting { key: "vsync", label: "V-Sync", help: "Wait for the display's refresh: no tearing, a little more delay.", choices: &ON_OFF },
    Setting { key: "fullscreen", label: "Fullscreen", help: "Start in borderless fullscreen. F11 switches while playing.", choices: &ON_OFF },
    Setting {
        key: "scale",
        label: "Resolution",
        help: "How finely the game is drawn. Higher is sharper and asks more of the graphics card.",
        choices: &[
            (Number(1), "1x (480p)", false),
            (Number(2), "2x (960p)", true),
            (Number(3), "3x (1440p)", false),
            (Number(4), "4x (1920p)", false),
            (Number(5), "5x", false),
            (Number(6), "6x", false),
            (Number(7), "7x", false),
            (Number(8), "8x", false),
            (Word("native"), "The window's size", false),
        ],
    },
    Setting { key: "aspect", label: "Picture shape", help: "Widescreen or the classic 4:3 picture.", choices: &[(Word("16:9"), "16:9", true), (Word("4:3"), "4:3", false)] },
    Setting { key: "perf_monitor", label: "Performance monitor", help: "Show the frame rate and a frame-time graph while playing.", choices: &ON_OFF },
    Setting { key: "battery_saver", label: "Battery saver", help: "Show 30 frames a second while the game keeps running at 60.", choices: &ON_OFF },
    Setting {
        key: "gpu_vertex_pull",
        label: "Direct3D vertex pulling",
        help: "Use GPU vertex processing when the Direct3D startup check passes.",
        choices: &ON_OFF,
    },
    Setting { key: "ir_pointer", label: "Wii Remote pointer", help: "Aim the emulated Wii Remote with the mouse or right stick.", choices: &ON_OFF },
    Setting { key: "swap_jump_run_p1", label: "Player 1 gamepad", help: PAD_PROFILE_HELP, choices: &PAD_PROFILES },
    Setting { key: "swap_jump_run_p2", label: "Player 2 gamepad", help: PAD_PROFILE_HELP, choices: &PAD_PROFILES },
    Setting { key: "swap_jump_run_p3", label: "Player 3 gamepad", help: PAD_PROFILE_HELP, choices: &PAD_PROFILES },
    Setting { key: "swap_jump_run_p4", label: "Player 4 gamepad", help: PAD_PROFILE_HELP, choices: &PAD_PROFILES },
];

impl Setting {
    fn default_index(&self) -> usize {
        self.choices.iter().position(|c| c.2).unwrap_or(0)
    }
}

fn settings_file(dir: &Path) -> PathBuf {
    dir.join("settings.toml")
}

fn read_document(file: &Path) -> Result<Option<toml_edit::DocumentMut>, String> {
    match std::fs::read_to_string(file) {
        Ok(text) => text
            .parse()
            .map(Some)
            .map_err(|e| format!("{}: {e}", file.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", file.display())),
    }
}

/// The index of each of [`SETTINGS`]' current choice in `dir`'s
/// `settings.toml` (the game's default for anything missing or unknown).
pub fn read_settings(dir: &Path) -> [usize; SETTINGS.len()] {
    let table = std::fs::read_to_string(settings_file(dir)).ok().and_then(|s| s.parse::<toml::Table>().ok());
    std::array::from_fn(|i| {
        let s = &SETTINGS[i];
        let found = table.as_ref().and_then(|t| t.get(s.key)).and_then(|v| {
            s.choices.iter().position(|c| match c.0 {
                Flag(b) => v.as_bool() == Some(b),
                Number(n) => v.as_integer() == Some(n),
                Word(w) => v.as_str() == Some(w),
            })
        });
        found.unwrap_or_else(|| s.default_index())
    })
}

/// Sets one of [`SETTINGS`] in `dir`'s `settings.toml`, keeping the rest of
/// the file (the game's other settings and its comments) as it is.
pub fn write_setting(dir: &Path, setting: usize, choice: usize) -> Result<(), String> {
    let s = SETTINGS
        .get(setting)
        .ok_or_else(|| format!("Unknown setting {setting}"))?;
    let &(value, _, _) = s
        .choices
        .get(choice)
        .ok_or_else(|| format!("Invalid choice {choice} for {}", s.key))?;
    let file = settings_file(dir);
    let mut doc = read_document(&file)?.unwrap_or_default();
    doc[s.key] = match value {
        Flag(b) => toml_edit::value(b),
        Number(n) => toml_edit::value(n),
        Word(w) => toml_edit::value(w),
    };
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    std::fs::write(&file, doc.to_string()).map_err(|e| format!("{}: {e}", file.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nsmbw-launcher-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn versions() -> Vec<Version> {
        crate::versions::load(Path::new("no such folder")).0
    }

    #[test]
    fn state_round_trip() {
        let root = temp("state");
        let mut store = Store::load(root.clone());
        assert_eq!(store.state, State::default());
        store.state = State { selected: "newer".into(), skip_launcher: true, game_exe: r"bin\port.exe".into(), native_exe: r"engine\native.exe".into(), update_pending: "0.2.0".into(), update_told: "0.1.5".into(), options: BTreeMap::from([("nsmbw".to_string(), vec!["--no-audio".to_string(), "--fps".into(), "120".into()])]) };
        store.save();
        let again = Store::load(root.clone());
        assert_eq!(again.state, store.state);
        assert_eq!(again.game_exe(), root.join(r"bin\port.exe"));
        assert_eq!(again.native_exe(), root.join(r"engine\native.exe"));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn unconfigured_native_target_follows_the_port_installation() {
        let root = temp("native-target-location");
        let mut store = Store::load(root.clone());
        assert_eq!(store.native_exe(), root.join("native-nsmbw.exe"));
        store.state.game_exe = "bin/port.exe".into();
        assert_eq!(store.native_exe(), root.join("bin").join("native-nsmbw.exe"));
        std::fs::remove_dir(&root).unwrap();
    }

    #[test]
    fn each_version_has_its_own_folder() {
        let root = temp("dirs");
        let store = Store::load(root.clone());
        let v = versions();
        assert_eq!(store.version_dir(&v[0]), root);
        assert_eq!(store.version_dir(&v[1]), root.join("versions").join("newer"));
        assert_eq!(store.try_game_dir(&v[1]).unwrap(), None);
        let game = root.join("it's here").join("newer");
        store.set_game_dir(&v[1], Some(&game)).unwrap();
        assert_eq!(store.try_game_dir(&v[1]).unwrap(), Some(game));
        assert_eq!(store.try_game_dir(&v[0]).unwrap(), None);
        store.set_game_dir(&v[1], None).unwrap();
        assert_eq!(store.try_game_dir(&v[1]).unwrap(), None);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn input_settings_are_saved_for_the_selected_slots() {
        let dir = temp("input-settings");
        let choice = |key: &str| {
            SETTINGS
                .iter()
                .position(|setting| setting.key == key)
                .unwrap()
        };
        let ir = choice("ir_pointer");
        let p2 = choice("swap_jump_run_p2");
        let p4 = choice("swap_jump_run_p4");
        write_setting(&dir, ir, 1).unwrap();
        write_setting(&dir, p4, 1).unwrap();
        let settings = read_settings(&dir);
        assert_eq!([settings[ir], settings[p2], settings[p4]], [1, 0, 1]);
        std::fs::remove_file(settings_file(&dir)).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn a_setting_changes_and_the_rest_stays() {
        let dir = temp("settings");
        let defaults = read_settings(&dir);
        assert_eq!(SETTINGS[0].choices[defaults[0]].0, Number(60));
        assert_eq!(SETTINGS[3].choices[defaults[3]].0, Number(2));
        std::fs::write(
            settings_file(&dir),
            "# mine\nfps = 60\nvolume = 80\naspect = \"4:3\"\n\n[keyboard]\njump = \"X\"\n",
        )
        .unwrap();
        let now = read_settings(&dir);
        assert_eq!(SETTINGS[0].choices[now[0]].0, Number(60));
        assert_eq!(SETTINGS[4].choices[now[4]].0, Word("4:3"));
        write_setting(&dir, 0, 0).unwrap();
        write_setting(&dir, 1, 1).unwrap();
        let text = std::fs::read_to_string(settings_file(&dir)).unwrap();
        assert!(text.contains("# mine") && text.contains("volume = 80") && text.contains("[keyboard]") && text.contains("jump = \"X\""));
        assert!(text.contains("fps = 30") && text.contains("vsync = true"));
        // The new key went before the [keyboard] table, where the game reads it.
        assert!(text.find("vsync").unwrap() < text.find("[keyboard]").unwrap());
        let now = read_settings(&dir);
        assert_eq!((now[0], now[1]), (0, 1));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn legacy_interpolated_rate_displays_the_native_default() {
        let dir = temp("legacy-fps");
        std::fs::write(settings_file(&dir), "fps = 144\n").unwrap();
        let choice = read_settings(&dir)[0];
        assert_eq!(SETTINGS[0].choices[choice].0, Number(60));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn direct3d_vertex_pulling_is_an_opt_in_display_setting() {
        let dir = temp("vertex-pulling");
        let row = SETTINGS
            .iter()
            .position(|setting| setting.key == "gpu_vertex_pull")
            .unwrap();
        let file = settings_file(&dir);
        std::fs::write(&file, "renderer = \"d3d12\"\n\n[keyboard]\njump = \"X\"\n").unwrap();
        assert_eq!(read_settings(&dir)[row], 0);
        write_setting(&dir, row, 1).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        let table = text.parse::<toml::Table>().unwrap();
        assert_eq!(table["gpu_vertex_pull"].as_bool(), Some(true));
        assert_eq!(table["renderer"].as_str(), Some("d3d12"));
        assert_eq!(table["keyboard"]["jump"].as_str(), Some("X"));
        assert_eq!(read_settings(&dir)[row], 1);
        write_setting(&dir, row, 0).unwrap();
        assert_eq!(read_settings(&dir)[row], 0);
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn invalid_setting_and_choice_leave_the_file_intact() {
        let dir = temp("invalid-setting");
        let path = settings_file(&dir);
        let original = "fps = 60\n";
        std::fs::write(&path, original).unwrap();
        assert!(write_setting(&dir, SETTINGS.len(), 0).is_err());
        assert!(write_setting(&dir, 0, SETTINGS[0].choices.len()).is_err());
        assert_eq!(std::fs::read_to_string(path).unwrap(), original);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn malformed_settings_are_not_replaced() {
        let dir = temp("malformed-settings");
        let path = settings_file(&dir);
        let original = "[keyboard\n";
        std::fs::write(&path, original).unwrap();
        assert!(write_setting(&dir, 0, 0).is_err());
        assert_eq!(std::fs::read_to_string(path).unwrap(), original);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn settings_path_that_is_a_directory_reports_the_read_error() {
        let dir = temp("blocked-settings");
        let path = settings_file(&dir);
        std::fs::create_dir(&path).unwrap();
        let error = write_setting(&dir, 0, 0).unwrap_err();
        assert!(error.contains("settings.toml"));
        assert!(path.is_dir());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn changing_or_clearing_a_game_folder_keeps_other_port_settings() {
        let root = temp("port-keys");
        let store = Store::load(root.clone());
        let v = versions();
        let path = root.join("port.toml");
        std::fs::write(&path, "# mine\ngame_dir = 'old'\nfuture = true\n").unwrap();
        let game = root.join("disc");
        store.set_game_dir(&v[0], Some(&game)).unwrap();
        assert_eq!(store.try_game_dir(&v[0]).unwrap(), Some(game));
        assert!(std::fs::read_to_string(&path)
            .unwrap()
            .contains("future = true"));
        store.set_game_dir(&v[0], None).unwrap();
        let kept = std::fs::read_to_string(path).unwrap();
        assert!(kept.contains("# mine") && kept.contains("future = true"));
        assert_eq!(store.try_game_dir(&v[0]).unwrap(), None);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn malformed_port_settings_are_not_replaced_or_cleared() {
        let root = temp("malformed-port");
        let store = Store::load(root.clone());
        let v = versions();
        let path = root.join("port.toml");
        let original = "game_dir = [";
        std::fs::write(&path, original).unwrap();
        assert!(store.set_game_dir(&v[0], Some(&root.join("disc"))).is_err());
        assert!(store.set_game_dir(&v[0], None).is_err());
        assert_eq!(std::fs::read_to_string(path).unwrap(), original);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn relative_disc_paths_use_the_same_version_base_as_saves() {
        let root = temp("relative-disc");
        let store = Store::load(root.clone());
        let v = versions();
        let version_dir = store.version_dir(&v[1]);
        store.set_game_dir(&v[1], Some(Path::new("disc"))).unwrap();
        let save = version_dir.join("saves/nand");
        std::fs::create_dir_all(&save).unwrap();
        std::fs::write(save.join("marker"), b"save").unwrap();
        write_setting(&version_dir, 0, 0).unwrap();
        assert_eq!(
            store.try_game_dir(&v[1]).unwrap(),
            Some(version_dir.join("disc"))
        );
        assert_eq!(read_settings(&version_dir)[0], 0);
        assert_eq!(std::fs::read(save.join("marker")).unwrap(), b"save");
        assert_eq!(read_settings(&root)[0], 1);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn launch_reports_a_non_string_game_path() {
        let root = temp("launch-invalid-type");
        let store = Store::load(root.clone());
        let versions = versions();
        let version = &versions[0];
        std::fs::write(root.join("port.toml"), "game_dir = false\n").unwrap();
        let error = crate::launch::problem(&store, version, &versions).unwrap();
        assert!(error.contains("game_dir must be a string"));
        assert_eq!(
            crate::launch::start(&store, version, &versions, &[]).unwrap_err(),
            error
        );
        assert!(!root.join(crate::launch::LOG).exists());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn launch_reports_a_missing_disc_in_the_version_directory() {
        let root = temp("launch-missing-disc");
        let store = Store::load(root.clone());
        let mut version = versions().remove(0);
        version.data = Some("versions/playable".into());
        store
            .set_game_dir(&version, Some(Path::new("disc")))
            .unwrap();
        let wanted = store.version_dir(&version).join("disc");
        let error = crate::launch::problem(&store, &version, &[]).unwrap();
        assert!(error.starts_with("The game folder is not there any more"));
        assert!(error.contains(wanted.to_str().unwrap()));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn launch_rejects_a_corrupt_disc_header_before_checking_the_executable() {
        let root = temp("launch-invalid-disc");
        let store = Store::load(root.clone());
        let versions = versions();
        let version = &versions[0];
        let game = root.join("disc");
        store.set_game_dir(version, Some(&game)).unwrap();
        std::fs::create_dir_all(game.join("files")).unwrap();
        std::fs::create_dir(game.join("sys")).unwrap();
        std::fs::write(game.join("sys/boot.bin"), b"bad dump").unwrap();
        let error = crate::launch::problem(&store, version, &versions).unwrap();
        assert_eq!(error, "sys\\boot.bin is not a Wii disc header.");
        assert_eq!(
            crate::launch::start(&store, version, &versions, &[]).unwrap_err(),
            error
        );
        assert!(!root.join(crate::launch::LOG).exists());
        std::fs::remove_dir_all(root).unwrap();
    }
}
