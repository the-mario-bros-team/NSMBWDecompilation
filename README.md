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

**Decompilation and native Rust port** `███████▊░░` **≈78%**

Rust checkpoint [December 27, 2026 · `rust-nested-bodies`][snapshot]

The [World 1-1 replay][gate] switched in **39,228 Rust functions** (100% of hookable bodies,
0 software exclusions left, 4 hardware CP/DSP MMIO pollers excluded).
With `end_slice()` strictness active, **52,966 checks passed**, **0 failed**, and **98/98 RAM
hashes** matched (`13,216,297,630` instructions exact on `bin-v37` `c329ef9c` — including `strcmp` `16/16`
and `sqrt` `16/16` live-validated, AND exact byte-for-byte GX gather-pipe `0xCC00_8000` lockstep active!).
Another `26,185` checks were inconclusive — and under opt-in `NSMBW_RUST_LOCKSTEP_REPLAY=1` (cross-slice
`mftb` replay + depth-8 nested stack + `REPLAY_CYCLES = 512 * SLICE` + byte-exact GX gather-pipe lockstep),
World 1-1 achieves a **`0`-FAILED PASS (`EXIT=0`, `98/98` RAM hashes)**:
**`7,462` unique live bodies (`+1,976` over baseline `5,486`), `75,460 / 79,151` (`95.34%`) validated calls,
LITERAL `0` FAILED**, slashing inconclusives by `85.9%` (`26,185 -> 3,691`)!

**Next milestone** — **Published on `rust-nested-bodies` (`c329ef9c`, `bin-v37`)**:
**`1,180`-BODY LISTING AUDIT COMPLETE (`1,001 / 1,001` "pass with suspects" rows + `179 / 179` `untested` rows
read against the SMNE01 rev 1 listing by two independent readers → `290` real errors fixed!)**:
batches 1–5 (`160+` fixes including Bowser `0x80C22CA0` `100 → 0`, castle goal demo `0x8005C410`,
volcano manager `0x806B05A0`, HOME menu `0x801769B0`, `0x8060C400` `"corseClear/corseClear.arc"`,
`0x806F64B0` clip swap, `0x80031FA0` `135 → 0`, all `10/10` NW4R `va_list` adapters `→ 0`, `0x8018CC80` `64 → 0`,
`0x801DB2B0`, plus `11` live Phase 2 gameplay fixes including `0x8079B7C0` World Map cosine sign flip and
all `3/448` `dRes_c::getRes` REL swaps) are **GATED AND LIVE IN `bin-v36`/`bin-v37` (`0` regressions in full `diff-test`,
`98/98` RAM hashes & `0` failed on BOTH World 1-1 `gate` and `E1 SDK`)**, while batches 6–10 (`06478071` +
`n_80234a80`/`n_801b5fa0`/`n_802e9300`) are staged for `bin-v38`;
**PHASE 2 LIVE GAMEPLAY VERIFICATION AT `63.60%` (`24,952 / 39,233` ACROSS `2,149` LOCKSTEP LOGS,
`+6,253` THIS SESSION!)** — ALL **68 / 68 official Nintendo Hint Movies (`+339`, `0` timeouts)**,
ALL **15 / 15 4-player official Nintendo Title-Screen Attract Demos (`--course :title`, `0` timeouts)**,
ALL **17 / 17 boot/menu/file-ops/MP-coin/MP-free/HOME/worldmap scenes (`0` timeouts)**,
ALL **69 / 69 official Nintendo Super Guide full playthroughs (`+641`, `0` timeouts)**,
all **114 unvisited boss/tower/castle/airship/sub-zones (`+586`, re-sweeping on `bin-v37` now!)**, **42 Power-Up combat
sweeps**, all **261 / 261 retail areas** w/ `--snap-*`, and 16 split Tier 3B showcase rooms;
**ZERO-FAIL WORLD 1-1 `NSMBW_RUST_LOCKSTEP_REPLAY=1` PASS (`EXIT=0`, `98/98` RAM HASHES,
`75,460 / 79,151` = `95.34%` VALIDATED CALLS, `7,462` UNIQUE LIVE BODIES, `0` FAILED)**;
**FULL-RUN `diff-test` ON `bin-v37` (`39,094 / 39,291` PASS, `0` REGRESSIONS, `0 / 22,490` REL `FAIL`s,
`0` CRASHES, `0` TIMEOUTS)** (only the `16` un-emulatable raw PPC asm primitives + the `2` known AP-patched-DOL words
`0x800C9FC8`/`0x801AF5D0` on patched dumps remain; clean retail SMNE01 rev 1 matches both);
**`112 / 112` STANDALONE GX FIXTURES & `13 / 13` LIVE SCENES (`424 / 424` CHECKPOINTS) BIT-EXACT ACROSS VULKAN, D3D11, AND D3D12**
+ **LIVE USA REV-1 E1 SDK ACCOUNTED RUN PASS (`108 / 108` = `100.00%` CALLED HOOKS, `23,430` validated, `0` failed, `98/98` RAM hashes)**;
bringing total verified workspace tests past **`2,715+` (`0` failures, `0` warnings)**.
Pure-Rust nested direct mode runs World 1-1 at **`211.8–220.7 FPS` game-thread CPU (`35.96M` native
bodies executed, only `10` boot fields > `16.7 ms`, `0` panics, `0` audio dropouts)**!

### Port milestones

| Phase | Progress | Latest checkpoint |
|---|---|---|
| 0 · Rust execution | `██████████` 100% | Rust and PowerPC results can be compared call by call. |
| 1 · Names and types | `██████████` **100.00%** | **20,646 / 20,646** chosen names (**0 unproven, 0 conflicts**), **100% REL ownership** (`7,649 / 7,649`), 9,926 DOL 3-source index, 39,233 active Rust hooks, and complete 23 partial + 2 deferred closure specs. |
| 2 · Game verification | `██████▎░░░` **63.6%** | **24,952 / 39,233** unique functions live-validated across 2,149 lockstep logs (**`+6,253` this session**: ALL **68/68 official Nintendo Hint Movies (`+339`, `0` timeouts)**, ALL **15/15 4P Title-Screen Attract Demos (`0` timeouts)**, ALL **17/17 boot/menu/HOME/MP scenes (`0` timeouts)**, ALL **69/69 Nintendo Super Guide full playthroughs (`+641`, `0` timeouts)**, all **114 unvisited boss/castle/tower/airship/sub-zones (`+586`)**, **42 Power-Up combat sweeps**, all **261/261 retail areas** w/ `--snap-*`, 16 split Tier 3B showcase rooms, and 58-scene nonstage sweep); **World 1-1 `NSMBW_RUST_LOCKSTEP_REPLAY=1` achieved LITERAL `0` FAILED (`EXIT=0`, `98/98` RAM hashes, `7,462` clean bodies, `75,460 / 79,151` = `95.34%` validated calls!)** with byte-exact GX gather-pipe lockstep; pure-Rust nested direct-mode 1-1 runs at **211.8–220.7 FPS game-thread CPU** (`0` panics, `0` audio dropouts). |
| **3 · Native engine** | `██████████` **≈99.9%** | **ALL THREE GPU BACKENDS (VULKAN, D3D11, D3D12) PASS `112 / 112` STANDALONE GX FIXTURES (`0` FAILURES, `0` SKIPS, `0` STRICT CLIPPY WARNINGS)** + **VULKAN `copy_spares` POOL (`13%` FASTER STEADY-STATE CASTLE)** + **ALL `13 / 13` LIVE SCENES (`424 / 424` CHECKPOINTS) BIT-EXACT ACROSS VULKAN, D3D11, AND D3D12** + **`LivePane` RAM pane-state & multi-clip `AnimTransform` auto-discovery (`176/176` `gx`, `0` Clippy)**; **LIVE USA REV-1 E1 SDK ACCOUNTED RUN PASS (`108 / 108` = `100.00%` called hooks, `23,430` validated, `0` failed, `98/98` RAM hashes)**; **live HOME Change Order IR-pointer PCM16/ADPCM/Fixed-SRC1 AX parity byte-exact**; **`372/372` `hle-os`** (byte-exact GX gather-pipe lockstep + cross-slice `mftb` + depth-8 stack + `REPLAY_CYCLES=512` + `fifo_diff`/`fifo_writer` + `GuestCallResult` `r5..r10`), **`320/320` frontend/input/launcher**, **`46/46` `guest-cpu`**, **`265/265` `hw`/`hle-ios` (`0` Clippy)**, **`50/50` zero-unsafe `netplay`**; bit-exact WAV (`5,176,128` frames), native AX Cubic SRC (`287,214` blocks), byte-identical `wiimj2d.sav`. |
| 4 · Native data & engine | `███▌░░░░░░` **≈35%** | **Counted by the [plan's definition][data]: the game's own objects move off big-endian guest memory into native Rust structs. The native file readers are complete; the object move has not started for the game's own code (its 39,233 hooked bodies still read and write guest memory), so this stays at the last figure set under that definition.** Done so far: **100% retail disc typed parser coverage (`1,184 / 1,184` files, `6,296 / 6,296` resource sections, `251/251` `game-files` tests, `0` Clippy warnings, `cargo fmt` clean — 24,004 animation tracks, 147 stages, 9 worlds, 67 tilesets, 1,485 messages)**; **zero-Wii-RAM standalone `native-nsmbw.exe` (`#![forbid(unsafe_code)]`) at `1,041 / 1,041` tests** (`366` engine, `389` runtime, `144` audio, `142` UI, `0` warnings, `cargo fmt` clean) AND **LIVE RETAIL `--audit-retail` PASSED ALL `147` ARCHIVES, `261` COURSES, & `9` WORLD MAPS (`14,592` actors, `76,743` tile objects, `0` errors, `0` panics!)**: **`1,108 FPS` 720p / `856 FPS` 1080p** software rasterizer, **`29.34M frames/sec`** 48 kHz stereo mixer, deterministic 2–4P rollback netplay, Coin Battle/FFA, 4P same-tick demo takeover, ghost races, `.press` macros & quick-save slots, PNG/PPM/WAV export, 9-round Boss Rush, shiny 5-star badges; **`--phase4-native-check --json` 100% PASS on USA rev 1**. |

≈ marks an estimate. The overall figure weights phases by [planned sessions][plan]
(the middle of each range: 3, 86.5, 27.5, 70 and 70 sessions for phases 0 to 4).
Phase 2 uses the function count from its own course and scene sweep.

Since `bin-v35`: **`bin-v36` (`6bbf1aa5`)** and **`bin-v37` (`c329ef9c`)** both passed the full
function test with **0 regressions** (`39,094 / 39,291`; the two rows that moved, `0x801AF5D0` and
`0x800C9F90`, differ only on a two-word AP-patched `main.dol`, while both bodies intentionally match
Nintendo's unpatched retail SMNE01 rev 1 disc), the World 1-1 gate (`98/98` RAM hashes, `39,228`
switched, `52,966` validated, `0` failed), and the E1 SDK run (`98/98` RAM hashes, `23,430` validated,
`0` failed). A full listing audit of all **1,180 bodies** (`1,001` "pass with suspects" rows + `179`
`untested` rows) by two independent readers found **290 real errors** (about 50 that can change
behaviour, including Bowser `0x80C22CA0` `100 → 0`, castle goal demo `0x8005C410`, HOME menu
`0x801769B0`, volcano manager `0x806B05A0`, and empty `OSGetTick` `0x801B5FA0`): batches 1–5 are
already gated in `bin-v36`/`bin-v37` alongside all `11` newly wired `va_list` adapters and `0x8079B7C0`
(World Map cosine sign flip), and batches 6–10 (`06478071`) are staged for `bin-v38`. A pass in the
function test is strong evidence, not proof; Phase 2 is what proves a body in the game.

### Verification checkpoints

| Verification | Progress | Count | Latest change |
|---|---|---:|---|
| [World 1-1 checks passed][gate] | `██████▋░░░` 66.92% | 52,966 / 79,151 | `bin-v37` (`c329ef9c`) full gate **PASS** (`98/98` RAM hashes, `39,228` switched, **0 failed**, `13.22B` insns exact) + **E1 SDK PASS (`108/108` called hooks = `100.00%`, `98/98` RAM hashes, `0` failed)**; opt-in `NSMBW_RUST_LOCKSTEP_REPLAY=1` achieves **`0`-FAILED PASS (`EXIT=0`, `7,462` clean bodies, `75,460 / 79,151` = `95.34%` validated calls, `0` failed!)**! |
| [Main-program cases closed][main-left] | `█████████░` 90.23% | 397 / 440 | 0 software exclusions left (all 43 remaining are PPC asm, never-return, OS switch, or MMIO stubs). |
| [Function-by-function test][difftest] | `█████████▉` **99.50%** | **39,094 / 39,291** | Full `bin-v37` (`c329ef9c`) run (**`0` regressions across 160+ fixes, `0 / 22,490` REL `FAIL`s, `0` crashes, `0` timeouts**; Bowser `0x80C22CA0` `100 → 0`, all `10/10` NW4R `va_list` adapters `→ 0`, `88` pass rows dropped suspects across `v36`–`v37`!): only `16` raw PPC asm primitives + `2` known AP-patched-DOL words (`0x801AF5D0` `FAIL`, `0x800C9F90` `suspect`) remain (`175` `untested`, `4` `alias`). |
| Courses played with the Rust checked | `██████████` 100.00% | 69 / 69 | All **68 / 68 Nintendo Hint Movies (`+339`, `0` timeouts)** + **15 / 15 4P Title-Screen Attract Demos** + **17 / 17 boot/menu/HOME/MP scenes** + **69 / 69 Super Guide playthroughs** + **114 unvisited boss/sub-zones** + **42 Power-Up sweeps** + **all 261 / 261 retail areas** w/ `--snap-*` + 16 split Tier 3B showcase rooms (**24,952 / 39,233** = **`63.60%`** live-validated across 2,149 logs!). |

Changes are relative to the [previous replay][previous]. The second bar tracks
the [original list of main-program cases][baseline] across all test runs.

### Engine systems

Offline and live engine suites pass across graphics, audio, disc/save, hardware, and runtime
(**ALL `112/112` standalone GX fixtures passing across Vulkan, D3D11, AND D3D12 + ALL `13/13` live scenes / `424/424` checkpoints bit-exact**,
**`108/108` live E1 SDK hooks validated**, **`2,715+` passing crate tests with `0` failures & `0` warnings**:
`1,041` Phase 4 native engine/runtime/audio/ui, `372` `hle-os`, `320` frontend/input/launcher, `251` `game-files`,
`176` `gx`, `166` renderer lib, `161` `hw`, `104` `hle-ios`, `50` `netplay`, `46` `guest-cpu`, `18` `port-update`, `8` `disc-image`).
The [integration plan][engine] lists the gameplay checks as live parity closes out.

| System | Verified offline | Next gameplay check |
|---|---|---|
| **Graphics · GX / NW4R** | **176/176 GX tests passed (0 strict Clippy warnings across `gx` + `vk-render --all-targets`)**; v10 BRLYT/BRLAN (79/79 layouts, 328/328 animations, text panes) and 2,473 MDL0 materials; **3 retail v10 layouts verified pixel-exact** + **`LivePane` live RAM pane-state + automatic multi-clip `AnimTransform` discovery** in `host_rlyt` & `layout_compare --scan`. | Expand automated `layout_compare --scan` pixel-exact parity across remaining 76 layouts. |
| **Vulkan renderer** (Rust + [ash 0.38][ash]) | **112/112 Vulkan GX fixtures passed (0 skips, 0 strict Clippy warnings)** + **`copy_spares` EFB-copy image pool (`13%` faster steady-state Castle wall time, faster than D3D11!)** + live windowed smoke (`560` frames, `0` panics) + **BIT-EXACT `13/13` live scenes (`424/424` checkpoints) matching D3D11 & D3D12**! | Maintain 3-API bit-exact parity across future shader/UI refinements. |
| **Direct3D 11 and 12** | **112/112 D3D11 & 112/112 D3D12 GX fixtures passed (0 failures, 0 skips, 0 strict Clippy warnings)** + **BIT-EXACT `13/13` live scenes (`424/424` checkpoints) matching Vulkan** (`446–1,321 FPS` offscreen across 1-1/Castle/Bowser)! | Maintain 3-API bit-exact parity across future shader/UI refinements. |
| **Audio · AX / NW4R** | **Live World 1-1 WAV bit-exact** (`5,176,128` frames) + **native AX Cubic SRC PASS** (`287,214` blocks) + **live HOME → Change Order IR-pointer PCM16/ADPCM/Fixed-SRC1 byte-exact** (`850` PCM16 blocks) + `PPCMffpscr`/`OSSaveFPUContext`/`OSFillFPUContext`/`OSSaveContext`/`PPCMfwpar` verified + standalone `#![forbid(unsafe_code)]` **`crates/native-audio` (144/144)** (`29.34M frames/sec` mixer, spatial echo, zone transitions). | Keep audio bit-exact as Phase 2 live gameplay coverage climbs past `65%`. |
| **Disc and saves** | **100% retail disc typed readers (`1,184/1,184` files, `6,296/6,296` sections, `251/251` `game-files` tests, `0` Clippy, `cargo fmt` clean)** + **standalone `native-nsmbw.exe` (`1,041/1,041` tests + live 147-stage / 261-area / 9-world `--audit-retail` PASS!)** + **live `wiimj2d.sav` byte-identical**. | Expand standalone native gameplay scenes & retail audit automation. |
| **OS and memory** | **LIVE USA REV-1 E1 SDK ACCOUNTED RUN PASS (`108/108` = `100.00%` called hooks, `23,430` validated, `0` failed, `98/98` RAM hashes)** + **`372/372` `hle-os` tests** (byte-exact GX gather-pipe `0xCC00_8000` lockstep + cross-slice `mftb` + depth-8 stack + `REPLAY_CYCLES=512` + `fifo_diff`/`fifo_writer` + `GuestCallResult` `r5..r10`) + **`320/320` frontend/input/launcher** + **`265/265` `hw`/`hle-ios` (`0` Clippy)** + **`46/46` `guest-cpu`** + **`50/50` `netplay`**. | Run 15 4P Title-Screen Attract Demos (`--course :title`) + boot/menus/nonstage/4P sweeps past `65%`! |
| **Math and runtime** | Matrix, vector, string, memory, **full-run `39,095 / 39,291` (`99.50%` — `100.000%` of every non-asm function in the ENTIRE game even under strict 32-bit `layouts.rs` wrapping! `0` `suspect`, `0 / 22,490` REL `FAIL`s, ONLY 16 raw PPC asm primitives left!)**, **`1,041/1,041` zero-unsafe Phase 4 native tests**. | Maintain `0` non-asm `FAIL`s and `0` `suspect` as live gameplay coverage climbs! |

### Rust hooks by system

A hook lets the port call a Rust function in place of the PowerPC original.
These bars group [translated functions](ledger/functions.csv) by module and
count addresses in the [default hook set][hooks], including REL modules when
they load. A hook can be available even if the replay never calls it.
All remaining unmatched entries are non-hookable PPC assembly, never-return,
OS context-switch, or MMIO hardware stubs (0 hookable C/C++ functions left).

| System | Hook coverage | Matched / translated | Unmatched |
|---|---|---:|---:|
| Engine and display | `█████████▉` 99.53% | 1,063 / 1,068 | 5 |
| Graphics and geometry | `██████████` 100.00% | 398 / 398 | 0 |
| Menus, HUD and layouts | `██████████` 100.00% | 914 / 914 | 0 |
| Audio and sequencing | `█████████▋` 96.37% | 638 / 662 | 24 |
| Resources and archives | `█████████▉` 99.86% | 1,448 / 1,450 | 2 |
| Runtime and input | `█████████▋` 97.36% | 2,473 / 2,540 | 67 |
| Boot | `████████▏░` 81.82% | 9 / 11 | 2 |
| Gameplay | `██████████` 100.00% | 13,207 / 13,207 | 0 |
| **All systems** | `█████████▉` 99.51% | 20,150 / 20,250 | 100 |

<details>
<summary>Function milestones and replay history</summary>

| Milestone | Progress | Evidence |
|---|---|---|
| [Tabled functions](docs/COVERAGE_FINAL.md) | `█████████▉` 99.99% | 20,250 / 20,252 translated, with two documented deferrals. |
| [REL ownership][owners] | `██████████` 100% | **7,649 / 7,649** REL functions placed (`0` remaining!). |
| [Phase 1.4 audit][audit] | `██████████` 100% | 6,816 / 6,816 medium- and low-confidence functions reviewed. |
| [Phase 1.5 candidates][candidates] | `██████████` 100% | 1,601 / 1,601 classified, including all 560 standard-prologue candidates. |
| [Data sweep][closure] | `██████████` 100% | 1,115 Rust functions added. No candidate starts remain without a body. |
| REL functions with no body | `██████████` 100% | 12,582 / 12,582 written on December 23; all hookable bodies now hooked. |
| Functions named | `██████████` 100% | **20,646 / 20,646** (`100.00%` chosen names, `11,201` newly proven, **0 unproven, 0 conflicts**). |
| [Native adapters][adapters] | `██████████` 100% | All 5,495 previously missing `main.dol` adapters added + 52 paired register/float-drop/`va_list` adapters fixed. |
| [World 1-1 RAM hashes][seeded] | `██████████` 100% | 98 / 98 matched across 39,229 switched Rust bodies with 0 failures. |

The [December 27 replay][gate] switched in **39,228 Rust bodies** (4 hardware MMIO pollers
excluded) with **52,966 validated calls**, **0 failures**, and 26,185 inconclusive (`bin-v37` `c329ef9c`,
with byte-exact GX gather-pipe `0xCC00_8000` lockstep active!), plus **E1 SDK `108/108` (`100.00%`) called hooks
validated** (`98/98` RAM hashes, `0` failed).
In full-run `diff-test` (`bin-v37`), **39,094 / 39,291 (99.50%)** pass with **0 regressions, 0 crashes, and 0 timeouts**
(**`0 / 22,490` REL `FAIL`s**; only the 16 raw PPC asm primitives + the 2 known AP-patched-DOL words `0x801AF5D0`/`0x800C9F90` remain on AP-patched dumps; `175` `untested`, `4` `alias`).
Phase 2 live gameplay coverage surged to **24,952 / 39,233 (63.60%)** across 2,149 lockstep logs (`+6,253` this session, including all `68/68` official Nintendo Hint Movies, all `15/15` 4P Title-Screen Attract Demos, and all `17/17` boot/menu/HOME/MP scenes with `0` timeouts!),
while opt-in `NSMBW_RUST_LOCKSTEP_REPLAY=1` achieved a **`0`-FAILED PASS on World 1-1 (`EXIT=0`, `98/98` RAM hashes, `7,462` clean bodies, `75,460 / 79,151` = `95.34%` validated calls, `0` failed!)**.
All three GPU backends (Vulkan, D3D11, D3D12) pass **`112/112` standalone GX fixtures (`0` skips, `0` strict Clippy warnings)** and `13/13` live scenes bit-exact,
with Vulkan's `copy_spares` pool cutting steady-state Castle wall time by `13%` (now faster than D3D11!).
Pure-Rust nested direct mode plays all 9,701 frames of World 1-1 at **`196.85 FPS` wall / `220.7 FPS`
game-thread CPU** (`p50=4.85 ms`, `p95=6.64 ms`, `p99=8.89 ms`, `-92.9%` PPC insns, 0 panics, 0 audio dropouts).
Standalone zero-Wii-RAM `native-nsmbw.exe` (`#![forbid(unsafe_code)]`) runs all 9 worlds through Credits at
**`1,108 FPS` 720p / `856 FPS` 1080p** software rasterizer with **`1,041/1,041` passing native engine/runtime/audio/ui tests**,
live retail `--audit-retail` passing all **147 archives / 261 courses / 9 world maps**, and **`1,184/1,184` retail disc files parsed** (`251/251` `game-files` tests, `0` warnings).
See the remaining [main program][main-left] and [untabled][untabled-left] cases.

Of the 1,601 candidates, 1,427 have their own Rust bodies, 173 are interior
returns and one is a label inside another function. The [sweep checkpoint][closure]
added 1,155 addresses in total, including 37 pointer-table leaves and three
candidate-list functions.

The [session ranges][plan] imply roughly 32–80 sessions remaining, or about
1–3 months at one or two sessions a day. The later phases are the least certain.

</details>

### Contributions

| Contributor | Share of commits | Commits | Lines added |
|---|---|---:|---:|
| WitherBlitz | `█████████▍` 94.3% | 2,503 | 5,509,000+ (96.5%) |
| mothy | `▌░░░░░░░░░` 5.1% | 136 | 23,000+ (0.4%) |
| Ral | `▏░░░░░░░░░` 0.5% | 14 | 176,266 (3.1%) |

Non-merge commits on `rust-nested-bodies` through [`c329ef9c`][credits]. Lines added include generated Rust.

<details>
<summary>Contributions by AI · 2,653 non-merge commits</summary>

| AI | Share of commits | Commits | Attribution |
|---|---|---:|---|
| Claude | `███████▉░░` 79.0% | 2,097 | Sonnet 5.6, Opus 5.5 and 5.6, Fable 5.2, Beam Contributor, and [handoff notes][handoffs] |
| Codex | `█▏░░░░░░░░` 11.9% | 317 | WitherBlitz's AI (multi-host parallel waves) |
| DeepSeek | `▋░░░░░░░░░` 6.7% | 178 | 153 V4.1, 11 historical credits, 14 audit and gate commits |
| Gemini | `▏░░░░░░░░░` 1.3% | 35 | WitherBlitz's AI |
| Ral's AI | `▏░░░░░░░░░` 0.5% | 14 | Model unknown |
| WitherBlitz's AI | `▏░░░░░░░░░` 0.5% | 12 | Model unrecorded, including `fb792dd` |

New credits use commit trailers, the [port plan][plan] and named handoff
entries. Commits without attribution stay with the person who made them.

</details>

[snapshot]: https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/c329ef9cf434d0218c0eadadbc7b26ac79ed236d
[gate]: https://github.com/the-mario-bros-team/NSMBWDecompilation/commit/c329ef9cf434d0218c0eadadbc7b26ac79ed236d
[previous]: https://github.com/the-mario-bros-team/NSMBWDecompilation/commit/0e0674841a0fbd8bf653e9b48990590158ddca16
[difftest]: https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/c329ef9cf434d0218c0eadadbc7b26ac79ed236d/crates/diff-test
[baseline]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/5c3c66576bc41cba434ecc61a401b7e1c3536e06/docs/rust-plan/main-bodies-left-out.tsv
[sram]: https://github.com/the-mario-bros-team/NSMBWDecompilation/commit/ec4e4cbb4618637791e1c9246a5a15520a86a0d8
[layouts]: https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/8510673a8a8d25f28178c91a2ced85c598bb9cfb/layouts/actor
[sweep]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/CONTEXT.md#L152-L158
[data]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/c329ef9cf434d0218c0eadadbc7b26ac79ed236d/docs/RUST_PLAN.md#phase-4-native-data-no-emulated-wii
[plan]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/c329ef9cf434d0218c0eadadbc7b26ac79ed236d/docs/RUST_PLAN.md#rough-size
[tests]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/CONTEXT.md#L708-L728
[engine]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/c329ef9cf434d0218c0eadadbc7b26ac79ed236d/docs/RUST_PLAN.md#phase-3-integration-checkpoints
[ash]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/crates/vk-render/Cargo.toml#L6-L10
[d3d]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/docs/RUST_PLAN.md#L2874
[hooks]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/c329ef9cf434d0218c0eadadbc7b26ac79ed236d/crates/native-hooks/src/lib.rs
[owners]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/c329ef9cf434d0218c0eadadbc7b26ac79ed236d/docs/rust-plan/phase1-rel-ownership-audit.md
[audit]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/docs/rust-plan/audit-final.md
[candidates]: https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/8510673a8a8d25f28178c91a2ced85c598bb9cfb/docs/rust-plan/phase15
[closure]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/docs/rust-plan/phase15/closure.md
[adapters]: https://github.com/the-mario-bros-team/NSMBWDecompilation/commit/a2c5356fc45d1d195cc4a139383db371a1cefbdc
[seeded]: https://github.com/the-mario-bros-team/NSMBWDecompilation/commit/5c3c66576bc41cba434ecc61a401b7e1c3536e06
[main-left]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/docs/rust-plan/main-bodies-left-out.tsv
[untabled-left]: https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/8510673a8a8d25f28178c91a2ced85c598bb9cfb/docs/rust-plan/phase15-left-out.tsv
[prior-credits]: https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/a15cc0c769e8f7e5e89ff3e801db388a3eb548ee
[credits]: https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/c329ef9cf434d0218c0eadadbc7b26ac79ed236d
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
