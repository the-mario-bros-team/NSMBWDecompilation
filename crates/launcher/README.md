# The launcher

On first launch, choose your own disc image or extracted folder. The launcher
checks it and remembers the location in `port.toml`. Open **Game folder** to
change it. On either platform, unpack the full archive to a writable folder.

- **CachyOS** — Run `./nsmbw-launcher` next to `nsmbw-port`. The testing
  package targets x86-64-v3 and uses GTK 3, ALSA and Vulkan. To build both
  executables from a clean checkout, run
  `cargo build --locked --release -p launcher -p frontend`.
- **Windows** — Start `nsmbw-launcher.exe` next to `nsmbw-port.exe` and
  keep the `compat` folder. `scripts\build-windows.ps1` builds all three
  executables. The v0.0.1 test release uses the portable ZIP.

## Windows installation

A release comes as a zip and as a setup program
(`nsmbw-port-v<version>-windows-x64-setup.exe`, made from the release
folder by `scripts\make-installer.ps1` with Inno Setup 6). The setup program
installs for the current user, without admin rights, to
`%LOCALAPPDATA%\Programs\NSMBW Port`, puts **NSMBW Port** (the launcher) in
the Start menu, and adds an uninstaller to Settings > Apps. The folder stays
the player's to write to, as the launcher and the game's updater need.
Uninstalling removes the programs and shortcuts; settings and saves stay.

The zip and the setup program carry the same files:

```
nsmbw-launcher.exe       the launcher, built for any x86-64 processor
nsmbw-port.exe           the game, for x86-64-v3 (AVX2, FMA, BMI2)
compat\nsmbw-port.exe    the game for older processors, x86-64-v2 (SSE4.2, POPCNT)
LICENSE.txt
README.txt
```

The zip has them in one folder, `nsmbw-port-v<version>\`. Keep the `compat`
folder next to `nsmbw-port.exe`.

`scripts\build-windows.ps1 -Out <folder> -Target <cargo target folder>`
builds the three programs into a release folder (each in a target folder of
its own: `<Target>`, `<Target>-compat` and `<Target>-launcher`, as their
`RUSTFLAGS` differ) and adds `LICENSE.txt`; README.txt is written by hand.
It refuses to run while `crates\game-recomp\gen` holds recompiled code
(releases never carry it) unless `-Local` is given.

## Older processors: the compat build

`nsmbw-port.exe` is built for x86-64-v3 (`.cargo/config.toml`): Intel
Haswell, AMD Excavator or newer. For processors without AVX2, FMA or BMI2,
the release also holds `compat\nsmbw-port.exe`, the same game built for
x86-64-v2 (Intel Nehalem, AMD Bulldozer or newer), as NSMB-Wii-Recompilation
does. Its results are the same: where there is no FMA instruction, the
guest's fused multiply-adds are done in software (`guest_cpu::fp::fma_soft`,
on `libm::fma`) with the instruction's results bit for bit, only slower
(`crates/guest-cpu/tests/soft_fma.rs`).

- **The launcher** checks the processor (`src/cpu.rs`) and starts
  `compat\nsmbw-port.exe` instead of `nsmbw-port.exe` when one of
  x86-64-v3's features is missing; the game's folder check (`--check`) uses
  the same program. The launcher is built for any x86-64 so that it runs
  there too, and says so when a processor lacks even x86-64-v2.
- **The game started directly** (a shortcut, a script): code built for
  x86-64-v3 may use AVX2 or BMI2 anywhere, even in `main`'s first lines,
  so the check in `nsmbw-port.exe` is written in assembly
  (`crates/frontend/src/cpu_guard.rs`) and runs from the C runtime's
  initialiser table (`.CRT$XCB`) before `main` and before any Rust
  initialiser. On a processor without x86-64-v3 it starts
  `compat\nsmbw-port.exe` with the same command line, folder and standard
  handles, waits, and leaves with its exit code; if that program cannot be
  started, it says why (standard error and a message box) instead of
  crashing. The compat build checks for x86-64-v2 the same way. Stopping
  the first program does not stop the compat one it started: start the
  game from the launcher, which starts the compat build itself.
- **Testing:** the environment variable `NSMBW_FORCE_COMPAT`, set to
  anything, makes the launcher and `nsmbw-port.exe` use the compat build
  on any processor. The compat build says `compat build` on its first line
  of output.
- **Updates:** the zip holds `compat\nsmbw-port.exe`, and the updater
  installs every file of the zip, so both builds are updated together. The
  compat build, which runs from `compat\`, updates the installation above
  it (`port_update::install_dir`) and starts its own new copy.

## What it does

- **Play** starts `nsmbw-port.exe --game <folder>` for the selected version and
  closes. If the game stops at once, the launcher stays and says what the game
  said.
- **Skip Launcher** (next to Play): from the next start the launcher starts
  the game straight away. Holding **Shift** while it starts, or **Back** on an
  Xbox controller, or `--launcher`, shows it again. A start that cannot reach
  the game (a moved folder, a missing program) shows the launcher with the
  reason.
- **Switch Version** chooses which game is played. Each version has its own
  colours, title and picture, and its own game folder, settings and saves.
- **Game folder**: a folder browser that works with a controller (Windows' own
  dialog is one button away; a folder can also be dropped on the window). The
  launcher reads the game ID and revision from `sys\boot.bin`, says what it
  found, refuses anything the version does not accept with the reason, and
  then runs the game's own validation (`nsmbw-port --check`).
- **Disc images**: an ISO, WBFS, RVZ or WIA (also CISO, GCZ, NFS, TGC) can be
  picked instead (the **Disc image** button, the browser, dropping it on the
  window, or `nsmbw-launcher <image>`, as Windows' Open with does). Its game
  ID and revision are read from the image first, so another disc is refused
  before anything is written; then it is extracted once, with a progress bar,
  to the version's `game` folder (as `game.importing` until it is whole), the
  way Dolphin's Extract Entire Disc lays it out, and used like any game
  folder. The reading is `crates/disc-image`, on Encounter's `nod` crate (MIT
  OR Apache-2.0). The Android app imports images the same way.
- **Settings**: display, Wii Remote aiming, and the gamepad profile of each
  player slot. These choices are stored in that version's `settings.toml`.
  **Configured** uses the frontend's gamepad bindings. **Swap jump/run**
  exchanges those two actions, including their button combinations.
  For one launch, use `--ir-pointer` or repeat
  `--controller-profile 2:swap-jump-run` with the desired player number.
  Online, each peer uses its local player 1 controls. Its mapped buttons,
  motion and virtual IR aim are sent with the field input.
- **Updates**: asks the release source for a newer release and shows a notice
  (`crates/port-update`). See below for what the game still has to do.
- **Controllers**: every screen. D-pad or left stick moves, A confirms, B goes
  back, Y opens Switch Version, X is "use this folder" in the browser, Start
  plays, the bumpers step through versions. Keyboard: arrows or WASD, Enter,
  Esc, Tab, F, Q/E; F11 is fullscreen. The hints at the bottom follow the
  device last used. A controller does nothing while the window is not in
  front.

## Art

Before a game folder is set, everything on screen is drawn by the launcher's
own code (`scene.rs`). Once it is set, the launcher shows the game's own art,
**read from the player's game folder at run time and never stored**:

- the background: the game's own course background models
  (`files/Object/bgA_*.arc`, `bgB_*.arc`), drawn live (`gamebg.rs`);
- the art card: the game's Wii Menu banner (`files/opening.bnr`), played with
  its animations (`banner.rs`);
- the course previews around it (`gameart.rs`).

Which files those are is part of each version's data. No image, logo, font or
sound of the game is in this repository; the type is Windows' own Segoe UI,
read from the system.

## What is kept where

Everything is under the folder the launcher is in (or `--root <folder>`):

| File | What |
|---|---|
| `launcher.toml` | the selected version, Skip Launcher, extra game options per version (`[options]`), the game program when it is not `nsmbw-port.exe` here |
| `update.toml` | whether to look for updates, and where (shared with the game) |
| `versions.toml` | optional: replaces the built-in list of versions |
| `port.toml`, `settings.toml`, `saves\nand`, `nsmbw-port.log` | the original game's: this folder is its working folder, so running `nsmbw-port.exe` here directly plays the same game with the same saves |
| `versions\<id>\…` | the same four for every other version |

## Adding a version

Versions are data: `src/versions.toml` (built in), or a `versions.toml` next
to the launcher. A `[[version]]` gives its name, the discs it accepts (game
ID, revision, files that must or must not be there), whether the port can
play it today (and the reason when not), the art to read from its game
folder, and its theme (colours and the drawn scene). The file's header
explains each field. No code changes are needed.

Newer Super Mario Bros. Wii is listed with `playable = false`: the port's
engine runs only the original USA disc's code, so its Play stays off and
says why. Its folder can already be set (ID `SMNE03` with `files\NewerRes`).

## Updates, and what the game still has to do

`crates/port-update` holds the check: `Config::load(folder)` reads
`update.toml`, `check(&config)` asks the release source (GitHub's "latest
release" JSON, or a file or address holding the same) and compares the tag
with `port_update::VERSION`. The launcher's notice offers the release's
page; the game installs it (below).

With Skip Launcher on, the launcher is not shown, so it makes the check
after starting the game and, when a release is found, shows itself once at
the next start. The game makes the same check itself
(`crates/frontend/src/play.rs`, `check_for_update`), so updates do not
depend on the launcher: a newer release is said at the bottom left of the
picture for ten seconds, and the Settings window (F10, or a game menu's
Settings button) asks once a run whether to update. Yes downloads the
release's `-windows-x64.zip` (with a progress bar and Cancel), checks its
size and, when GitHub gives one, its SHA-256, and installs it next to the
programs (`port_update::install`): each replaced file is moved aside first
and everything is put back if one fails; settings, saves, caches and logs
are never touched. The game then closes and starts again with the same
options. A release without a Windows download offers its web page instead.
Test runs (`--frames`, `--press`, `--shot`, `--unpaced`, `--headless`) do
not ask the release source.

A release's zip holds the programs (`nsmbw-port.exe`,
`compat\nsmbw-port.exe`, `nsmbw-launcher.exe` and what they need), at its
root or in one folder (see Installing). Raise
`crates/port-update/Cargo.toml`'s version before building a release:
otherwise the new build finds itself out of date.

The release source defaults to this repository's releases
(`port_update::DEFAULT_SOURCE`); `update.toml`'s `source`, or the
environment variable `NSMBW_UPDATE_SOURCE`, replaces it (a local file works,
for testing). `port_update::VERSION` is the crate's own version: raise it
when a release is cut.

## Footprint

The launcher draws 60 frames a second while something is happening, 30 while
it only shows its drifting picture, 2 while another window is in front, and
none while minimised; it hands back the memory it needed only at start; and
it closes when the game starts. Measured on the development PC (in front,
idle, with a game's art loaded): about 4% of one core, 2% of the graphics
card, and 12 to 30 MB of memory in use.

## Testing without hands

As `nsmbw-port` has `--press` and `--shot`:
`nsmbw-launcher --root <folder> --script 30:down,45:a --shot 90:out.png --frames 120`
drives the menus with controller moves at given frames
(`up down left right a b x y start lb rb`) and the mouse
(`point@<x>x<y>`, `click@<x>x<y>`, the window being 720 units tall), saves
the window's picture, and closes. Set `NSMBW_UPDATE_SOURCE` to a local file
for such runs, so that nothing is asked of the network.
`cargo test -p launcher -p port-update` runs the unit tests.
