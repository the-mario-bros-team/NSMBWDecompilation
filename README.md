# NSMBW → Rust reconstruction

Source-level Rust reconstruction of **New SUPER MARIO BROS. Wii**
(SMNE01, build `r37675`), derived from the shipped PowerPC binary.

This is not a playable game yet, and it is not Nintendo source. Every function
is reconstructed from the binary, with its Ghidra evidence cited.

## Progress

**Phase 1.4’s listing audit is complete.** All 6,816 bodies in the current
medium- and low-confidence inventory are settled. The seeded 1-1 lockstep replay
matched all 98 RAM hashes, with 12,664 successful validations and zero failures.
[Phase 1.4 audit and replay results](https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/a3bc0ebc8c116a8f31a165fe888beead164fa573/docs/rust-plan/audit-final.md)

**Hook wiring is done: 22,995 Rust bodies run in the seeded 1-1 gate with zero
lockstep failures.** Every tabled body registers by default (10,527 generated
`main.dol` adapters plus 9,972 REL) except 108 documented exclusions, and
2,569 untabled Phase 1.5 bodies are switched in. The ones left out, mostly
system bodies the gate cannot run and bodies whose results still differ, are
listed with their reasons. The gate matched all 98 RAM hashes and validated
394,335 calls at the default 256 budget on the gated set (25,749 at budget 8
on the full merged set).
[Gate checkpoint](https://github.com/the-mario-bros-team/NSMBWDecompilation/commit/5c3c665)

**Phase 1.5’s candidate lists are complete at 1,601 of 1,601.** The
checkpoint adds 1,155 untabled Rust function addresses across the candidate lists,
pointer tables, and data-referenced sweeps. The `main.dol` data sweep reports
zero start-like targets without a body.
[Phase 1.5 checkpoint](https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/85f1e213b9ea1babad2e730a0aa6eeead1aefc2c)

**Phase 4 is at an estimated 15% implementation.** Native U8, BRRES, BRLYT,
and BRSTM readers passed offline checks. [Phase 4 checkpoint](https://github.com/the-mario-bros-team/NSMBWDecompilation/commit/0b8f6513c330cfe86f0c9c6712f68a6e45b75877)

**Phase 3 is at an estimated 90% implementation.** The offline integration
gates passed. Live E1 gameplay verification awaits the Phase 2 baseline.
[Offline checkpoint](https://github.com/the-mario-bros-team/NSMBWDecompilation/commit/0def32f37cc838eb054988d6206ac5249d5366e0)

```text
Overall Decompilation & Native Rust Port (Phases 0-4)
[███████████░░░░░░░░░]  55%  (estimate weighted by planned sessions per phase)
Estimated time remaining: ~66–165 planned sessions (~1.1–5.5 months at 1–2 sessions/day)
Last updated: 2026-12-13 (refreshed every other active day)

Key Milestones
  Tabled transcriptions  [████████████████████]  99.99% (20,250 / 20,252, with 2 documented deferrals)
  Phase 1.5 first pool   [████████████████████] 100.0%  (560 / 560 standard-prologue candidates transcribed)
  Phase 1.5 all lists    [████████████████████] 100.0%  (1,601 / 1,601 accounted for, 1,427 with their own Rust bodies)
  Phase 1.5 data sweep   [████████████████████] 100.0%  (1,115 Rust bodies added, 0 start-like targets without a body)
  Switched & lockstep    [████████████████████]  99.5%  (22,995 / 23,139 switched incl. untabled, 98/98 seeded 1-1 hashes, 0 failed)
  Phase 1.5 switched     [████████████████████]  98.5%  (2,569 / 2,609 untabled bodies switched, 40 left out with reasons)
  Switch-ready adapters  [████████████████████] 100.0%  (5,495 / 5,495 tabled bodies have native adapters)

Per-Phase Progress
  Phase 0  Runnable Rust & Lockstep   [████████████████████] 100%  complete
  Phase 1  Names, Types & Rust Bodies [█████████████░░░░░░░]  65%  estimated, 124 actor layouts, hook wiring done (22,661 bodies gated), typing in progress
  Phase 1.4 audit coverage            [████████████████████] 100.0%  (6,816 / 6,816 in the current audit inventory)
  Phase 2  Full-Game Verification     [██████░░░░░░░░░░░░░░]  32%  4,805 / 15,039 bodies checked across 147 courses and 27 scenes
  Phase 3  Replace Wii Engine Layers  [██████████████████░░]  90%  estimated, offline save, audio, GX and SDK gates verified
  Phase 4  Native Data (No Emulator)  [███░░░░░░░░░░░░░░░░░]  15%  estimated, native asset readers verified offline

Work by AI (462 non-merge commits on rust-guest-memory through a15cc0c)
  Claude                         [██████████░░░░░░░░░░]  51.1%  236 (196 Opus 5.5, 12 Fable 5.2, 28 Beam Contributor)
  Deepseek                       [████████░░░░░░░░░░░░]  38.5%  178 (all WitherBlitz's AI)
  Codex                          [█░░░░░░░░░░░░░░░░░░░]   3.7%   17
  Ral's AI (model unknown)       [█░░░░░░░░░░░░░░░░░░░]   2.8%   13
  WitherBlitz (model unrecorded) [░░░░░░░░░░░░░░░░░░░░]   2.4%   11
  Gemini                         [░░░░░░░░░░░░░░░░░░░░]   1.5%    7

Work by Owner's AI (commits / lines added)
  WitherBlitz's AI   [███████████████████░]  97.2%  (449 commits, 3,438,812 lines added, 95.1% of lines)
  Ral's AI           [█░░░░░░░░░░░░░░░░░░░]   2.8%  ( 13 commits,   176,265 lines added,  4.9% of lines)
```

> The contribution totals use `rust-guest-memory` at `a15cc0c`; the two untagged commits since `a3bc0ebc` (`a2c5356`, `a939197`) are counted as WitherBlitz (model unrecorded). The Phase 1.4 audit uses [`rust-guest-memory` at `a3bc0ebc`](https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/a3bc0ebc8c116a8f31a165fe888beead164fa573). Four bodies from the original 6,820-body audit inventory were promoted to high confidence and retain their verdicts. The seeded replay had 496 inconclusive calls. [Audit and replay details](https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/a3bc0ebc8c116a8f31a165fe888beead164fa573/docs/rust-plan/audit-final.md)
> Switch-ready adapters counts the 5,495 tabled `main.dol` bodies that had a Rust body but no adapter at `a3bc0ebc`; `crates/native-hooks/src/generated.rs` now carries 10,527 main and 9,972 REL adapters. [Switch commit](https://github.com/the-mario-bros-team/NSMBWDecompilation/commit/a2c5356fc45d1d195cc4a139383db371a1cefbdc)
> Switched & lockstep and Phase 1.5 switched use the seeded 1-1 gate: 98/98 RAM hashes, 13,216,297,630 instructions, 22,995 bodies switched (10,527 generated main + 9,972 REL adapters and 2,569 gated untabled bodies, minus the 108 documented `EXCLUDED` exclusions in `crates/native-hooks/src/lib.rs`), 0 failed. Bodies left out, with reasons: [Main left out](https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/5c3c665/docs/rust-plan/main-bodies-left-out.tsv) · [Phase 1.5 left out](https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/5c3c665/docs/rust-plan/phase15-left-out.tsv)
> Tabled bodies register by default except the 108 documented `EXCLUDED` bodies in `crates/native-hooks/src/lib.rs` (never-returns, `asm!`-only stubs, hardware polls and checker artefacts); `NSMBW_RUST_BODIES_GATED_ONLY=1` restores the gated-only set.
> Phase 1.5 uses [the sweep checkpoint at `85f1e21`](https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/85f1e213b9ea1babad2e730a0aa6eeead1aefc2c). Phase 2 uses [the measured baseline at `2a6a096c`](https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/2a6a096ca1b5cd14eec1bb0c18052b66686bbbac). Phase 3 uses [the engine checkpoint at `0def32f`](https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/0def32f37cc838eb054988d6206ac5249d5366e0). Phase 4 uses [the native asset checkpoint at `0b8f651`](https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/0b8f6513c330cfe86f0c9c6712f68a6e45b75877).
> Moving live subsystems off guest memory depends on verifying their Rust callers. [Phase 4 plan](https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/0b8f6513c330cfe86f0c9c6712f68a6e45b75877/docs/RUST_PLAN.md#phase-4-native-data-no-emulated-wii)
> The implemented paths, integration gates, and full Phase 3 claim are recorded in the project notes. [Port plan](https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/0def32f37cc838eb054988d6206ac5249d5366e0/docs/RUST_PLAN.md#phase-3-integration-checkpoints) · [Handoff](https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/a3bc0ebc/CONTEXT.md#holding)
> The weighted estimate uses the midpoints of the planned session ranges. The remaining sessions use the outstanding share of each planned range.
>
> The three candidate lists include 560 standard-prologue functions, 348 leaf stubs, and 519 unreferenced starts with their own Rust bodies. The remaining 174 entries are 173 audited interior returns and one label covered by its enclosing body. [Candidate lists and evidence](https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/85f1e21/docs/rust-plan/phase15)
> The public checkpoint counts 1,155 new Rust function addresses since `494eba2`. The two data sweeps account for 909 and 206 of them. The other 40 are three candidate-list bodies and 37 pointer-table leaves. [Sweep notes](https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/85f1e21/docs/rust-plan/phase15/closure.md) · [Classified data targets](https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/85f1e21/docs/rust-plan/phase15/data-interior.md)
>
> Deepseek's total includes 153 commits authored as DeepSeek V4.1, 11 historical commits credited to Deepseek by WitherBlitz, and 14 commits from the documented Phase 1.4 R1 through gate checkpoint.
> WitherBlitz's owner total includes nine commits with no recorded model. Ral's 13 commits are identified by owner in the handoff.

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
| 5–7 — verification, matching, port | queued |
| Windows port | queued, see `docs/PORT_WINDOWS.md` |

Coverage: `docs/COVERAGE_FINAL.md` is the authoritative summary;
`docs/COVERAGE.md` and `docs/PROGRESS.md` are generated views. Gates:
`cargo check` = 0, `doc-lint` = 0. Next targets: `docs/NEXT_STEPS.md`.

The 20,252 count is the Ghidra `functions.tsv` inventory, and it is now fully
accounted for: 20,250 translated plus two documented `game::bases` deferrals
(`0x806E2BF0`, `0x80697090`). It is **not** the whole binary. Wave 226 found
2,457 prologue-verified function starts outside `functions.tsv`; waves 228-238
translated 259 of them (251 exact `fn_<address>` names, 8 suffixed or semantic
names), so **2,198 remain**, and 371 corpus entries are aliases of other slots
(one body serves every slot that names it). Untabled bodies are tracked in
`work/wave228/` through `work/wave238/` and in `docs/COVERAGE_FINAL.md`, never
in the ledger.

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
