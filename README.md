# NSMBW → Rust reconstruction

[Project site](https://the-mario-bros-team.github.io/NSMBWDecompilation/) ·
[Progress](https://the-mario-bros-team.github.io/NSMBWDecompilation/progress/) ·
[Docs](https://the-mario-bros-team.github.io/NSMBWDecompilation/docs/) ·
[Symbols](https://the-mario-bros-team.github.io/NSMBWDecompilation/symbols/) ·
[Findings](https://the-mario-bros-team.github.io/NSMBWDecompilation/findings/) ·
[AI index](https://the-mario-bros-team.github.io/NSMBWDecompilation/llms.txt)

Source-level Rust reconstruction of **New SUPER MARIO BROS. Wii**
(SMNE01, build `r37675`), derived from the shipped PowerPC binary.

The Rust port, [source layout](docs/LAYOUT.md) and [verification tools](scripts/rust-gate.ps1)
are on `main`. Reconstruction is in progress. Bring your own game dump.

## Progress

**Decompilation and native Rust port** `██████▏░░░` **≈61%**

Rust checkpoint [December 24, 2026 · `rust-guest-memory`][snapshot]

The [World 1-1 replay][gate] switched in **36,162 Rust functions**.
Of the 32,042 checks, **30,563 passed**, **0 failed** and **1,479 were inconclusive**.

**Next milestone** — finish playing every course with the Rust functions checked,
using the game's Super Guide recordings, and fix what the function-by-function test
found. The all-Rust mode now plays World 1-1 to the end: 421 s against 373 s for the
interpreter. It has not been tried at 60 fps in a window.

### Port milestones

| Phase | Progress | Latest checkpoint |
|---|---|---|
| 0 · Rust execution | `██████████` 100% | Rust and PowerPC results can be compared call by call. |
| 1 · Names and types | `████████░░` ≈80% | Every function has Rust and a name, and raw memory offsets are down 97%. Many names and layouts are still unproven. |
| 2 · Game verification | `███▊░░░░░░` 37.6% | 13,618 / 36,238 functions run in levels and compared with the original, up from 8,517. |
| **3 · Native engine** | `█████████░` **≈90%** | Offline tests passed. Live comparisons await the Phase 2 playthrough. |
| 4 · Native data | `█▌░░░░░░░░` ≈15% | [U8, BRRES, BRLYT and BRSTM readers][data] passed offline tests, and more file readers have unit tests. Live objects still use Wii memory. |

≈ marks an estimate. The overall figure weights phases by [planned sessions][plan].
Phase 2 uses the function count from its own course and scene sweep.

### Verification checkpoints

| Verification | Progress | Count | Latest change |
|---|---|---:|---|
| [World 1-1 checks passed][gate] | `█████████▌` 95.38% | 30,563 / 32,042 | No failures; unchanged by the newest code. |
| [Main-program cases closed][main-left] | `█████▍░░░░` 53.41% | 235 / 440 | Not re-measured since December 18. |
| [Function-by-function test][difftest] | `█████████▍` 93.31% | 33,873 / 36,302 | New. 1,662 differed on some input, not all reachable in play; 62 of them fixed since, not re-tested. |
| Courses played with the Rust checked | `████████▊░` 86.96% | 60 / 69 | New. Differences and crashes found are being fixed. |

Changes are relative to the [previous replay][previous]. The second bar tracks
the [original list of main-program cases][baseline] across all test runs.

### Engine systems

The [December 6 checkpoint][tests] passed 718 engine tests. The [integration plan][engine]
lists the gameplay checks to run once the Phase 2 recording is ready.

| System | Verified offline | Next gameplay check |
|---|---|---|
| **Graphics · GX / NW4R** | [138 GX tests][tests] passed. Models and layouts matched reference color and depth. | Compare draw commands and frame output across scenes. |
| **Vulkan renderer** (Rust + [ash 0.38][ash]) | [105 Vulkan GX tests][tests] passed. Khronos validation passed for the model and layout test. | Compare rendered frames against the same replay on Vulkan. |
| **Direct3D 11 and 12** | [Three model and animation tests][d3d] passed on each backend. | Check both backends against the reference frames. |
| **Audio · AX / NW4R** | PCM and ADPCM loops matched samples and interrupt timing. | Compare the full audio stream through loops and effects. |
| **Disc and saves** | Tests read disc files and resumed a save from a checkpoint. | Save, reload and compare the resulting files. |
| **OS and memory** | Scheduler, alarm, message queue and heap tests passed. | Check wake order, interrupts and allocations. |
| **Math and runtime** | Matrix, vector, string and memory operations passed isolated tests. | Compare return values, RAM writes and timing at game call sites. |

### Rust hooks by system

A hook lets the port call a Rust function in place of the PowerPC original.
These bars group [translated functions](ledger/functions.csv) by module and
count addresses in the [default hook set][hooks], including REL modules when
they load. A hook can be available even if the replay never calls it.

| System | Hook coverage | Matched / translated | Unmatched |
|---|---|---:|---:|
| Engine and display | `█████████▉` 99.06% | 1,058 / 1,068 | 10 |
| Graphics and geometry | `█████████▉` 98.74% | 393 / 398 | 5 |
| Menus, HUD and layouts | `█████████▉` 98.80% | 903 / 914 | 11 |
| Audio and sequencing | `█████████▋` 96.37% | 638 / 662 | 24 |
| Resources and archives | `█████████▉` 99.66% | 1,445 / 1,450 | 5 |
| Runtime and input | `█████████▋` 95.67% | 2,430 / 2,540 | 110 |
| Boot | `████████▏░` 81.82% | 9 / 11 | 2 |
| Gameplay | `█████████▉` 99.95% | 13,200 / 13,207 | 7 |
| **All systems** | `█████████▉` 99.14% | 20,076 / 20,250 | 174 |

<details>
<summary>Function milestones and replay history</summary>

| Milestone | Progress | Evidence |
|---|---|---|
| [Tabled functions](docs/COVERAGE_FINAL.md) | `█████████▉` 99.99% | 20,250 / 20,252 translated, with two documented deferrals. |
| [REL ownership][owners] | `█████████▉` 99.62% | 7,620 / 7,649 previously unassigned functions placed, 29 remaining. |
| [Phase 1.4 audit][audit] | `██████████` 100% | 6,816 / 6,816 medium- and low-confidence functions reviewed. |
| [Phase 1.5 candidates][candidates] | `██████████` 100% | 1,601 / 1,601 classified, including all 560 standard-prologue candidates. |
| [Data sweep][closure] | `██████████` 100% | 1,115 Rust functions added. No candidate starts remain without a body. |
| REL functions with no body | `██████████` 100% | 12,582 / 12,582 written on December 23; most have not run yet. |
| Functions named | `██████████` 100% | None is named only by its address; 10,426 names are read from bodies and unproven. |
| [Native adapters][adapters] | `██████████` 100% | All 5,495 previously missing `main.dol` adapters added. |
| [World 1-1 RAM hashes][seeded] | `██████████` 100% | 98 / 98 matched in the December 10 replay. |

The [December 10 replay][seeded] switched in 20,092 tabled and 2,569 untabled
functions. It validated 394,335 calls with zero failures and 13,605 inconclusive.
The [exclusion list][hooks] now contains 64 addresses. The checker skips
[SRAM initialization][sram] because it cannot reproduce the hardware transfer.
See the remaining [main program][main-left] and [untabled][untabled-left] cases.

Of the 1,601 candidates, 1,427 have their own Rust bodies, 173 are interior
returns and one is a label inside another function. The [sweep checkpoint][closure]
added 1,155 addresses in total, including 37 pointer-table leaves and three
candidate-list functions.

The [session ranges][plan] imply roughly 58–144 sessions remaining, or about
1–5 months at one or two sessions a day. The later phases are the least certain.

</details>

### Contributions

| Contributor | Share of commits | Commits | Lines added |
|---|---|---:|---:|
| WitherBlitz | `█████████▊` 97.3% | 2,081 | 5,200,447 (96.5%) |
| MothyMoss | `▎░░░░░░░░░` 2.0% | 43 | 9,846 (0.2%) |
| Ral | `▏░░░░░░░░░` 0.7% | 14 | 176,266 (3.3%) |

Non-merge commits on `rust-guest-memory` through [`207e3bd9`][credits]. Lines added include generated Rust.

<details>
<summary>Contributions by AI · 2,138 non-merge commits</summary>

| AI | Share of commits | Commits | Attribution |
|---|---|---:|---|
| Claude | `████████▉░` 89.3% | 1,910 | 1,649 Sonnet 5.6, 203 Opus 5.5 and 5.6, 12 Fable 5.2, 30 Beam Contributor, 16 from [handoff notes][handoffs] |
| DeepSeek | `▊░░░░░░░░░` 8.3% | 178 | 153 V4.1, 11 historical credits, 14 audit and gate commits |
| Codex | `▏░░░░░░░░░` 0.8% | 17 | WitherBlitz's AI |
| Ral's AI | `▏░░░░░░░░░` 0.7% | 14 | Model unknown |
| WitherBlitz's AI | `▏░░░░░░░░░` 0.6% | 12 | Model unrecorded, including `fb792dd` |
| Gemini | `▏░░░░░░░░░` 0.3% | 7 | WitherBlitz's AI |

New credits use commit trailers, the [port plan][plan] and named handoff
entries. Commits without attribution stay with the person who made them.

</details>

[snapshot]: https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/b8cd6486fff3794816963c709ceb9433670c6957
[gate]: https://github.com/the-mario-bros-team/NSMBWDecompilation/commit/b8cd6486fff3794816963c709ceb9433670c6957
[previous]: https://github.com/the-mario-bros-team/NSMBWDecompilation/commit/b595ecf8d3cf1c2461e316ecc8cefc8b4b0a1634
[difftest]: https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/b8cd6486fff3794816963c709ceb9433670c6957/crates/diff-test
[baseline]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/5c3c66576bc41cba434ecc61a401b7e1c3536e06/docs/rust-plan/main-bodies-left-out.tsv
[sram]: https://github.com/the-mario-bros-team/NSMBWDecompilation/commit/ec4e4cbb4618637791e1c9246a5a15520a86a0d8
[layouts]: https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/8510673a8a8d25f28178c91a2ced85c598bb9cfb/layouts/actor
[sweep]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/CONTEXT.md#L152-L158
[data]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/docs/RUST_PLAN.md#phase-4-native-data-no-emulated-wii
[plan]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/docs/RUST_PLAN.md#rough-size
[tests]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/CONTEXT.md#L708-L728
[engine]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/docs/RUST_PLAN.md#phase-3-integration-checkpoints
[ash]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/crates/vk-render/Cargo.toml#L6-L10
[d3d]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/docs/RUST_PLAN.md#L2874
[hooks]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/crates/native-hooks/src/lib.rs#L17046-L17205
[owners]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/CONTEXT.md#L112-L149
[audit]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/docs/rust-plan/audit-final.md
[candidates]: https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/8510673a8a8d25f28178c91a2ced85c598bb9cfb/docs/rust-plan/phase15
[closure]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/docs/rust-plan/phase15/closure.md
[adapters]: https://github.com/the-mario-bros-team/NSMBWDecompilation/commit/a2c5356fc45d1d195cc4a139383db371a1cefbdc
[seeded]: https://github.com/the-mario-bros-team/NSMBWDecompilation/commit/5c3c66576bc41cba434ecc61a401b7e1c3536e06
[main-left]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/docs/rust-plan/main-bodies-left-out.tsv
[untabled-left]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/docs/rust-plan/phase15-left-out.tsv
[prior-credits]: https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/a15cc0c769e8f7e5e89ff3e801db388a3eb548ee
[credits]: https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/207e3bd9031a2017043e6bda2fe3d710d1f77036
[handoffs]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/f5dbddaa2839038b09dbeced4b91ae4c127b3b43/CONTEXT.md#L315-L578

## New here?

Read in this order:

1. **[docs/READING_GUIDE.md](docs/READING_GUIDE.md)** — how the repo is layered
2. **[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)** — machine, memory map, boot flow
3. **[docs/BOOT_CHAIN.md](docs/BOOT_CHAIN.md)** — entry point to game startup
4. **[docs/COVERAGE_FINAL.md](docs/COVERAGE_FINAL.md)** — authoritative
   translation and untabled-corpus accounting
5. **[docs/COVERAGE.md](docs/COVERAGE.md)** — what is translated vs total
6. **[docs/PROGRESS.md](docs/PROGRESS.md)** — measured percentage per module
7. **[docs/FUNCTION_INDEX.md](docs/FUNCTION_INDEX.md)** — every translated function
8. **[docs/GLOSSARY.md](docs/GLOSSARY.md)** — DOL, REL, U8, BRRES, GX, AX, r13
9. **[docs/ORGANIZATION.md](docs/ORGANIZATION.md)** — why range modules exist and how they become semantic modules
10. **[docs/PROMOTION.md](docs/PROMOTION.md)** — exact staging → semantic destination map
11. **[docs/PIPELINE.md](docs/PIPELINE.md)** — evidence → translation → gates workflow
12. **[docs/RUST_STYLE.md](docs/RUST_STYLE.md)** — the documentation standard

## What is where

| Path | Contents |
|---|---|
| `src/boot/` | entry, CRT, `memcpy`/`memset`, cache flush, init tables |
| `src/runtime/` | OS init, allocator, scheduler, DVD, input, C++ runtime |
| `src/engine/` | game startup and main loop |
| `src/subsystems/` | unclassified address-range extraction (parallel lanes) |
| `src/platform.rs` | big-endian volatile access + indirect calls |
| `work/ghidra/main-gb/export/` | evidence: 10,276 decompiled C functions |
| `work/arcs/index.json` | 820 U8 archives / 2,933 members |
| `work/rels/` | decompressed RELs + structural metadata |
| `docs/` | architecture, formats, coverage, port plan |
| `ledger/` | per-function status/confidence/evidence |

## Status

| Stage | State |
|---|---|
| 0 — inventory, U8 index, LZ11 RELs, DOL→ELF | done |
| 1 — Ghidra 12.1.4 + Gekko_Broadway (20,252 funcs exported) | done |
| 2 — boot/OS/engine core + semantic promotion | done |
| 3 - REL decompilation + Waves 2-239 | inventory complete: 20,250 / 20,252 (99.99%) |
| 4 — resources/engine/gameplay expansion | in progress |
| 5–7 — verification, matching, port | In progress. See the [Rust plan](docs/RUST_PLAN.md) and [replay results](#progress). |
| Windows port | [Frontend](crates/frontend) and [launcher](crates/launcher) available for testing. |

Coverage: `docs/COVERAGE_FINAL.md` is the authoritative summary;
`docs/COVERAGE.md` and `docs/PROGRESS.md` are generated views. Gates:
`cargo check` = 0, `doc-lint` = 0. Next targets: `docs/NEXT_STEPS.md`.

The 20,252 count is the Ghidra `functions.tsv` inventory, and it is now fully
accounted for: 20,250 translated plus two documented `game::bases` deferrals
(`0x806E2BF0`, `0x80697090`). The [Phase 1.5 sweep](docs/rust-plan/phase15/closure.md)
tracks additional functions outside this inventory. The ledger keeps the
original module groupings for coverage and uses the [move log](docs/rust-plan/MOVED.tsv)
to point to each function's current Rust file.

## Reading a function

```rust
/// Copies `len` bytes, then flushes data cache + invalidates icache.
/// # Original
/// - Ghidra: `FUN_80004364` at `0x80004364` (668 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80004364_FUN_80004364.c`
/// # Confidence
/// high — matches the canonical CodeWarrior `memcpy` shape.
```

Addresses are virtual (`0x80004000` base), not file offsets. Confidence means
evidence strength, not code quality.

## Build

```powershell
.\scripts\check.ps1
```

If local script execution is disabled on this machine, run:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\check.ps1
```

Runs `cargo check`, the doc linter, and regenerates the ledger, function index,
coverage and progress. `cargo check` needs no linker; a Windows binary later
requires Visual Studio Build Tools. The port plan is separate
(`docs/PORT_WINDOWS.md`).

To preview the [GitHub Pages site](website/), use a full clone of `main`
with its merge history, then run `python website/build.py`
and `python -m http.server 8000 --directory out/website --bind 127.0.0.1`.
The [Pages workflow](.github/workflows/pages.yml) rebuilds from the progress
tables above, the ledger and the pinned Rust checkpoint on pushes to `main`.

## The port's HD textures and mods

The port (`crates/frontend`) reads these from folders beside its `port.toml`,
and the Settings window's **Mods** tab turns them on and off:

- `texture_packs\<name>\`: a Dolphin texture pack (`tex1_*.png` or `.dds`,
  anywhere under that folder, so Dolphin's `Load\Textures\SMN` folder works
  as it is). It only changes what is drawn, so each player in a net game
  chooses for themselves. The pack made for this game is the **New Super
  Mario Bros. Wii HD Texture Pack** v2.81 (PNG edition) by **Bighead, razius,
  jaco8, CDAMJC and Amon1995**. Get it from its own Dolphin forum thread and
  put its `SMN` folder in `texture_packs\NSMBW_HD_v2.81\`. No pack is
  included in this repository.
- `texture_dumps = true` in `settings.toml`: every texture no pack replaces
  is written to `texture_dumps\` under its pack name, to make a pack from.
- `mods\<name>\`: files laid out like the disc's `files\` folder are used
  instead of the disc's own from the next start. Mods load in name order,
  and a later one's file wins. They are off in net games.

## The port's controllers

Controllers are read through SDL 3, which `crates/input` builds from source
(building the port needs CMake and a C compiler). If CMake's Visual Studio
generator can't build anything on your PC ("No CMAKE_C_COMPILER could be
found"), build with `CMAKE_GENERATOR=Ninja` and the `ninja` that comes with
Visual Studio (`Common7\IDE\CommonExtensions\Microsoft\CMake\Ninja`) on `PATH`.

- **Motion sensors** (Settings > Gameplay > Motion Sensors, on by default): on
  a controller that has them (DualShock 4, DualSense, Switch Pro, Joy-Cons and
  the others SDL knows), turning it like a steering wheel tilts the Wii Remote
  (full tilt at 30°, nothing under 4°) and a sharp jolt shakes it. Gravity is
  followed as you play, so there is nothing to calibrate. A stick or trigger
  bound to Tilt comes first while it is pushed. `[controller] motion_sensors`
  in `settings.toml`.
- **Bluetooth passthrough** (experimental, off by default, Windows): the game's
  own Bluetooth stack drives real Wii Remotes through a spare USB Bluetooth
  adapter, as on a Wii. Not yet tried with a real adapter or remote.
  1. Use a spare USB Bluetooth adapter, not the one your keyboard, mouse or
     headphones use. As with Dolphin's passthrough, a Broadcom BCM20702 or
     CSR8510 A10 chip works best.
  2. Give it the WinUSB driver with [Zadig](https://zadig.akeo.ie): *Options >
     List All Devices*, pick the adapter (check its USB ID so it is not your
     PC's own Bluetooth), choose **WinUSB** and **Replace Driver**. To give it
     back to Windows: Device Manager > the adapter > *Uninstall device* with
     its driver, then unplug and replug it.
  3. Turn on **Settings > Gameplay > Bluetooth Passthrough** and restart the
     game. Adapters on any other driver are left alone; the console says why
     none could be used, and the keyboard and controllers then play as usual.
  4. Pair each remote once: press **F8**, then the red SYNC button under the
     remote's battery cover. After that, any button connects it. Holding F8
     for 10 seconds forgets every pairing.

  While it is on, the keyboard and controllers don't drive the game. It is
  off in net games and scripted runs. Pairings are kept in
  `saves\bt-passthrough\`, apart from the emulated remotes'. The console's
  `[bluetooth]` lines say what happened.

To check without the game: `cargo run -p input --example controllers` lists the
controllers SDL finds with their accelerometer and the tilt it makes, and says
which adapter passthrough would use. `NSMBW_INPUT_LOG=1` prints each change of
a remote's buttons, shake or tilt as it goes to the game.

## Legal

Use your own dump. No game assets or extracted content are redistributed here.

## Credits

- Player 1's character pick (the Settings window's Gameplay tab) is mkwcat's
  Gecko code "Player 1 Can Change Character"
  ([mkwcat/gecko-codes](https://github.com/mkwcat/gecko-codes), `nsmbw/`),
  Copyright (c) 2024 mkwcat, used under the MIT License; the notice is in
  `crates/hle-os/src/p1_character.rs`.
- The Android app's GPU Driver option loads an imported driver with
  [libadrenotools](https://github.com/bylaws/libadrenotools) and its
  liblinkernsbypass, Copyright (c) 2021 Billy Laws, used under the BSD
  2-Clause License; the source and both licence texts are in
  `android/third_party/libadrenotools` (see its `NOTICE.md` there).
- The other versions of the game (Europe, ...) find what the port names by
  its USA address through NSMBW-Updated's address map
  ([NSMBW-Community/NSMBW-Updated](https://github.com/NSMBW-Community/NSMBW-Updated),
  `code/address-map.txt`), by Ninji, CLF78 and RoadrunnerWMC, Copyright (c)
  2021 RoadrunnerWMC, used under the MIT License; the file and its notice are
  in `crates/game-version`. Each version's Player 1 character code is
  mkwcat's own for that version.
- Controllers: [SDL 3](https://libsdl.org) (zlib License), through the
  `sdl3-sys` bindings (zlib License).
- Bluetooth passthrough's USB access: [nusb](https://github.com/kevinmehall/nusb)
  (MIT or Apache-2.0). Its design follows Dolphin's real-adapter mode and
  WitherBlitz's NSMB-Wii-Recompilation.

## License

See [LICENSE](LICENSE). In short: the NSMBW Decomp project may not use any of this repository under any circumstances. Anyone else may fork it and do what they want with the fork; mods may use all of the code; a new repository that uses this code must credit NSMBWDecompilation explicitly. No game files are included: bring your own copy of New Super Mario Bros. Wii (USA, SMNE01, or Europe, SMNP01; revision 1).
